use super::*;

mod batches;
pub use batches::*;

/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_reset_all(
    pool: *mut c_void,
    defs: *const u16,
    ext: *const i32,
    seeds: *const u64,
    n: u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                if p.pending.iter().any(Option::is_some) {
                    return Err(Error::Busy);
                }
                if n as usize != p.env.n_slots() {
                    return Err(invalid("slot count mismatch"));
                }
                p.reserve(g)?;
                let len = product(n as usize, p.cards)?;
                p.env.reset_all(
                    g.read(defs, len)?,
                    g.read(ext, len)?,
                    g.read(seeds, n as usize)?,
                )
            })
        })
    }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_reset_slot(
    pool: *mut c_void,
    slot: u32,
    defs: *const u16,
    ext: *const i32,
    seed: u64,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                if p.pending.iter().any(Option::is_some) {
                    return Err(Error::Busy);
                }
                p.reserve(g)?;
                p.env.reset_slot(
                    slot as usize,
                    g.read(defs, p.cards)?,
                    g.read(ext, p.cards)?,
                    seed,
                )
            })
        })
    }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_encode_sync(
    pool: *mut c_void,
    id: i32,
    view: *const PrizelineOutView,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                let n = p.group(id)?;
                p.reserve(g)?;
                View::check(g, view, n, p.env.config().ctde_priv)?
                    .encode(|out| p.env.encode_sync(id, out).map(|_| ()))
            })
        })
    }
}

fn write_finished(
    out: Output<PrizelineFinishedGame>,
    count: Output<u32>,
    games: &[FinishedGame],
) -> Result<()> {
    let values: Vec<_> = games
        .iter()
        .map(|v| PrizelineFinishedGame {
            slot: v.slot,
            winner: v.winner,
            censored: u8::from(v.censored),
            _pad: [0; 3],
            decisions: v.decisions,
            seed: v.seed,
        })
        .collect();
    out.write(&values)?;
    count.set(values.len() as u32)
}

struct StepArgs {
    actions: *const i32,
    n: u32,
    slots: *const u32,
    defs: *const u16,
    ext: *const i32,
    seeds: *const u64,
    refills: u32,
    finished: *mut PrizelineFinishedGame,
    cap: u32,
}
impl StepArgs {
    fn check<'a>(
        &self,
        g: &mut Guard<'a>,
        p: &Pool,
        id: i32,
    ) -> Result<(StepInputs<'a>, Output<PrizelineFinishedGame>)> {
        let n = p.group(id)?;
        if self.n as usize != n || (self.cap as usize) < n || self.refills > self.n {
            return Err(invalid("invalid step dimensions"));
        }
        let num = self.refills as usize;
        let cards = product(num, p.cards)?;
        let step = StepInputs {
            actions: g.read(self.actions, n)?,
            refill_slots: g.read(self.slots, num)?,
            refill_decks_def: g.read(self.defs, cards)?,
            refill_decks_ext: g.read(self.ext, cards)?,
            refill_seeds: g.read(self.seeds, num)?,
        };
        Ok((step, g.output(self.finished, self.cap as usize)?))
    }
}

/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_step_sync(
    pool: *mut c_void,
    id: i32,
    actions: *const i32,
    n: u32,
    slots: *const u32,
    defs: *const u16,
    ext: *const i32,
    seeds: *const u64,
    refills: u32,
    finished: *mut PrizelineFinishedGame,
    cap: u32,
    count: *mut u32,
) -> i32 {
    let args = StepArgs { actions, n, slots, defs, ext, seeds, refills, finished, cap };
    unsafe { boundary(|g| args.sync(g, pool, id, count, None)) }
}

/// Fused one-barrier delivery. Use -1 for one group and 0/1 for two groups.
/// A -2 result commits the step and finishes. Resize and call encode_sync only.
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_step_and_encode_sync(
    pool: *mut c_void,
    id: i32,
    actions: *const i32,
    n: u32,
    slots: *const u32,
    defs: *const u16,
    ext: *const i32,
    seeds: *const u64,
    refills: u32,
    finished: *mut PrizelineFinishedGame,
    cap: u32,
    count: *mut u32,
    view: *const PrizelineOutView,
) -> i32 {
    let args = StepArgs { actions, n, slots, defs, ext, seeds, refills, finished, cap };
    unsafe { boundary(|g| args.sync(g, pool, id, count, Some(view))) }
}

impl StepArgs {
    fn sync(
        &self,
        g: &mut Guard<'_>,
        pool: *mut c_void,
        id: i32,
        count: *mut u32,
        view: Option<*const PrizelineOutView>,
    ) -> Result<()> {
        POOLS.with(pool, |p| {
            p.reserve(g)?;
            let (step, out) = self.check(g, p, id)?;
            let count = g.output(count, 1)?;
            let mut games = Vec::new();
            if let Some(view) = view {
                let view = View::check(g, view, self.n as usize, p.env.config().ctde_priv)?;
                // Validate all foreign outputs before committing any input.
                p.env.submit_step_and_encode(id, &step, self.cap as usize)?;
                let result = view.encode(|v| p.env.wait_group(id, &mut games, v));
                write_finished(out, count, &games)?;
                result.map(|_| ())
            } else {
                p.env.step_sync(id, &step, self.cap as usize, &mut games)?;
                write_finished(out, count, &games)
            }
        })
    }
}

/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_step_and_encode_async_submit(
    pool: *mut c_void,
    id: u32,
    actions: *const i32,
    n: u32,
    slots: *const u32,
    defs: *const u16,
    ext: *const i32,
    seeds: *const u64,
    refills: u32,
    finished: *mut PrizelineFinishedGame,
    cap: u32,
    view: *const PrizelineOutView,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                if id > 1 {
                    return Err(invalid("invalid async group"));
                }
                p.group(id as i32)?;
                p.reserve(g)?;
                let start = g.ranges.mark();
                let (step, finished) = StepArgs {
                    actions,
                    n,
                    slots,
                    defs,
                    ext,
                    seeds,
                    refills,
                    finished,
                    cap,
                }
                .check(g, p, id as i32)?;
                let view = View::check(g, view, n as usize, p.env.config().ctde_priv)?;
                let pending = Pending {
                    ranges: g.ranges.outputs_since(start),
                    view,
                    finished,
                };
                p.env
                    .submit_step_and_encode(id as i32, &step, cap as usize)?;
                p.pending[id as usize] = Some(pending);
                Ok(())
            })
        })
    }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_step_and_encode_async_wait(
    pool: *mut c_void,
    id: u32,
    count: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                p.reserve(g)?;
                let count = g.output(count, 1)?;
                let pending = p
                    .pending
                    .get_mut(id as usize)
                    .and_then(Option::take)
                    .ok_or(invalid("group has no pending submission"))?;
                let mut games = Vec::new();
                let result = pending
                    .view
                    .encode(|out| p.env.wait_group(id as i32, &mut games, out));
                write_finished(pending.finished, count, &games)?;
                result.map(|_| ())
            })
        })
    }
}

/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_priv_bags(
    pool: *mut c_void,
    slots: *const u32,
    n: u32,
    max_hand: u32,
    max_prizes: u32,
    hand: *mut i32,
    prizes: *mut i32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                if !p.env.config().ctde_priv {
                    return Err(invalid("privileged bags disabled"));
                }
                p.reserve(g)?;
                let slots = g.read(slots, n as usize)?;
                let (h, w) = (max_hand as usize, max_prizes as usize);
                let (hn, pn) = (product(h, slots.len())?, product(w, slots.len())?);
                let hand = g.output(hand, hn)?;
                let prizes = g.output(prizes, pn)?;
                let mut oh = vec![0; hn];
                let mut op = vec![0; pn];
                for (row, &slot) in slots.iter().enumerate() {
                    p.env.privileged_bags(
                        slot as usize,
                        &mut oh[row * h..(row + 1) * h],
                        &mut op[row * w..(row + 1) * w],
                    )?;
                }
                hand.write(&oh)?;
                prizes.write(&op)
            })
        })
    }
}
