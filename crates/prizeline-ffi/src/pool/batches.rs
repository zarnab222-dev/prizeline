//! Ticketed delivery. No worker receives a foreign address. After return
//! the handle retains only the address ranges of the outstanding copies.
use super::*;

/// # Safety
/// `policies` contains two u64 ids per global slot in seat order.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_configure_batches(
    pool: *mut c_void,
    policies: *const u64,
    n_slots: u32,
    row_multiple: u32,
    buffers: u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                if n_slots as usize != p.env.n_slots() {
                    return Err(invalid("slot count mismatch"));
                }
                p.reserve(g)?;
                let ids = g.read(policies.cast::<[u64; 2]>(), n_slots as usize)?;
                p.env.configure_batches(ids, row_multiple, buffers)
            })
        })
    }
}

struct Completion {
    finished: Output<PrizelineFinishedGame>,
    count: Output<u32>,
}

impl Pool {
    fn deliver(
        &mut self,
        g: &mut Guard<'_>,
        id: i32,
        buffer: u32,
        batch: *const PrizelineBatchView,
        completion: Option<Completion>,
    ) -> Result<()> {
        let (lo, hi) = self.env.group_range(id)?;
        let n = hi - lo;
        let desc = g.one(batch)?;
        if (desc.capacity as usize) < n {
            return Err(invalid("span and episode capacity below group size"));
        }
        let ticket = g.output(desc.ticket, 1)?;
        let count = g.output(desc.span_count, 1)?;
        let mark = g.ranges.mark();
        let spans = g.output(desc.spans, n)?;
        let episodes = g.output(desc.episodes, n)?;
        let view = View::check(g, desc.view, n, self.env.config().ctde_priv)?;
        let ranges = g.ranges.outputs_since(mark);
        let mut games = Vec::new();
        let result = view.encode(|out| {
            let published = if completion.is_some() {
                self.env.batch_wait(id, buffer, &mut games, out)?
            } else {
                self.env.batch_encode(id, buffer, out)?
            };
            // Each real row owns one episode id and at most one span.
            spans.write(published.spans)?;
            episodes.write(published.episodes)?;
            self.leased.push((published.ticket, ranges));
            Ok((published.ticket, published.spans.len() as u32))
        });
        match &result {
            Ok((t, n)) => {
                count.set(*n)?;
                ticket.set(*t)?;
            }
            Err(Error::BufferTooSmall { .. } | Error::Panic) => {
                count.set(0)?;
                ticket.set(0)?;
            }
            _ => {}
        }
        if let Some(c) = completion
            && matches!(
                &result,
                Ok(_) | Err(Error::BufferTooSmall { .. } | Error::Panic)
            )
        {
            write_finished(c.finished, c.count, &games)?;
        }
        result.map(|_| ())
    }
}

/// # Safety
/// See the crate-level tensor contract. Keep published data, spans and
/// episode ids disjoint and alive until release, including any device copy.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_batch_encode(
    pool: *mut c_void,
    id: i32,
    buffer: u32,
    batch: *const PrizelineBatchView,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                p.reserve(g)?;
                p.deliver(g, id, buffer, batch, None)
            })
        })
    }
}

/// # Safety
/// All nonempty input slices must be readable until return. Supply only
/// unpadded action rows, with global slot ids for refills.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_batch_submit(
    pool: *mut c_void,
    id: i32,
    ticket: u64,
    actions: *const i32,
    n_active: u32,
    slots: *const u32,
    defs: *const u16,
    ext: *const i32,
    seeds: *const u64,
    refills: u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                let n = p.group(id)?;
                let num = refills as usize;
                if n_active as usize > n || num > n - n_active as usize {
                    return Err(invalid("active and refill count exceed group size"));
                }
                p.reserve(g)?;
                let cards = product(num, p.cards)?;
                p.env.batch_submit(
                    id,
                    ticket,
                    &StepInputs {
                        actions: g.read(actions, n_active as usize)?,
                        refill_slots: g.read(slots, num)?,
                        refill_decks_def: g.read(defs, cards)?,
                        refill_decks_ext: g.read(ext, cards)?,
                        refill_seeds: g.read(seeds, num)?,
                    },
                )
            })
        })
    }
}

/// # Safety
/// Same storage contract as batch_encode. The completion sink must cover
/// every slot in the group and remain writable until return.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_batch_wait(
    pool: *mut c_void,
    id: i32,
    buffer: u32,
    batch: *const PrizelineBatchView,
    finished: *mut PrizelineFinishedGame,
    cap: u32,
    count: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                let (lo, hi) = p.env.group_range(id)?;
                if (cap as usize) < hi - lo {
                    return Err(invalid("finished capacity below group size"));
                }
                p.reserve(g)?;
                let sink = Completion {
                    finished: g.output(finished, cap as usize)?,
                    count: g.output(count, 1)?,
                };
                p.deliver(g, id, buffer, batch, Some(sink))
            })
        })
    }
}

/// # Safety
/// `ready` must be writable for one u32. This never commits a step.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_batch_ready(
    pool: *mut c_void,
    id: i32,
    ready: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                p.reserve(g)?;
                g.output(ready, 1)?.set(u32::from(p.env.batch_ready(id)?))
            })
        })
    }
}

/// # Safety
/// `out` must be writable for `cap` batches, `count` for one u32. Plan
/// descriptors can be copied or dropped immediately. Input leases remain live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_inference_batches(
    pool: *mut c_void,
    first: u64,
    second: u64,
    out: *mut PrizelineInferenceBatch,
    cap: u32,
    count: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                p.reserve(g)?;
                let out = g.output(out, cap as usize)?;
                let count = g.output(count, 1)?;
                p.plan.clear();
                p.plan.extend(p.env.inference_batches([first, second])?);
                count.set(p.plan.len() as u32)?;
                if p.plan.len() > cap as usize {
                    return Err(Error::BufferTooSmall { req_cap: [0; 6] });
                }
                out.write(&p.plan)
            })
        })
    }
}

/// # Safety
/// All reads, including asynchronous copies, from this batch must be complete.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_batch_release(pool: *mut c_void, ticket: u64) -> i32 {
    unsafe {
        boundary(|_| {
            POOLS.with(pool, |p| {
                let i = p
                    .leased
                    .iter()
                    .position(|(t, _)| *t == ticket)
                    .ok_or(invalid("unknown batch lease"))?;
                p.env.release_batch(ticket)?;
                p.leased.swap_remove(i);
                Ok(())
            })
        })
    }
}
