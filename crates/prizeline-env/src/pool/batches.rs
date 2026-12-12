//! Optional policy routing. The ticket authorizes one step. Its independent
//! storage lease prevents reuse while a consumer is still copying a batch.
use super::{
    ActiveEntry, Arc, EnvError, FinishedGame, GroupState, OutView, StepInputs, VecEnvPool,
};
use crate::OutMeta;
use std::sync::atomic::{AtomicU64, Ordering};

/// Real rows are contiguous. `padded_rows` is a device shape hint only.
/// The consumer must mask any extra rows it creates.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolicySpan {
    pub policy: u64,
    pub first_row: u32,
    pub rows: u32,
    pub padded_rows: u32,
    pub seq_len: u32,
}

/// One device batch for one frozen policy. For lane i, take rows[i] records
/// starting at first_row[i]. Concatenate in lane order, then pad once.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct InferenceBatch {
    pub policy: u64,
    pub first_row: [u32; 2],
    pub rows: [u32; 2],
    pub padded_rows: u32,
    pub seq_len: u32,
}

#[derive(Debug)]
pub struct ScheduledBatch<'a> {
    pub ticket: u64,
    pub meta: OutMeta,
    pub spans: &'a [PolicySpan],
    /// Opaque episode identities, indexed like active_slots. Pair with
    /// the global slot id. These never feed game or masking randomness.
    pub episodes: &'a [u64],
}

#[derive(Default)]
struct Plan {
    pending: Option<u64>,
    slots: Vec<usize>,
    episodes: Vec<u64>,
    spans: Vec<PolicySpan>,
}

pub(super) struct Schedule {
    policies: Box<[[u64; 2]]>,
    episodes: Vec<u64>,
    multiple: u32,
    buffers: u32,
    leases: Vec<(u32, u64)>,
    groups: [Plan; 2],
    started: bool,
}

impl Schedule {
    pub(super) fn invalidate(&mut self, gi: usize) {
        self.groups[gi].pending = None;
    }

    pub(super) fn new_episode(&mut self, slot: usize) {
        self.episodes[slot] = 0;
    }

    pub(super) fn reset_all(&mut self) {
        self.started = false;
        self.episodes.fill(0);
        for g in &mut self.groups {
            g.pending = None;
        }
        // A reset does not signal a transfer completion.
    }

    pub(super) fn route(&mut self, gi: usize, active: &mut [ActiveEntry<'_>]) {
        let policy = |e: &ActiveEntry<'_>| self.policies[e.global][e.seat as usize];
        // Sort descriptors only. Each payload moves directly from its worker
        // slab into the consumer's final row, including both privileged bags.
        active.sort_unstable_by_key(|e| (policy(e), e.global));
        let g = &mut self.groups[gi];
        g.slots.clear();
        g.spans.clear();
        for chunk in active.chunk_by(|a, b| policy(a) == policy(b)) {
            let rows = chunk.len() as u32;
            let seq = chunk.iter().map(|e| e.obs.seq_rows()).max().unwrap_or(0);
            g.spans.push(PolicySpan {
                policy: policy(&chunk[0]),
                first_row: g.slots.len() as u32,
                rows,
                padded_rows: rows.div_ceil(self.multiple) * self.multiple,
                seq_len: seq.div_ceil(16).saturating_mul(16),
            });
            g.slots.extend(chunk.iter().map(|e| e.global));
        }
    }

    fn publish(
        &mut self,
        gi: usize,
        buffer: u32,
        ticket: u64,
        meta: OutMeta,
    ) -> ScheduledBatch<'_> {
        self.started = true;
        self.leases.push((buffer, ticket));
        let g = &mut self.groups[gi];
        g.pending = Some(ticket);
        g.episodes.clear();
        for &slot in &g.slots {
            let generation = &mut self.episodes[slot];
            if *generation == 0 {
                *generation = ticket;
            }
            g.episodes.push(*generation);
        }
        ScheduledBatch {
            ticket,
            meta,
            spans: &g.spans,
            episodes: &g.episodes,
        }
    }

    pub(super) fn scatter(
        &self,
        gi: usize,
        lo: usize,
        n: usize,
        actions: &[i32],
    ) -> Result<Vec<i32>, EnvError> {
        let slots = &self.groups[gi].slots;
        if actions.len() != slots.len() {
            return Err(EnvError::InvalidArg("one action required per unpadded row"));
        }
        let mut scattered = vec![-1; n];
        for (&slot, &action) in slots.iter().zip(actions) {
            if action < 0 {
                return Err(EnvError::InvalidAction { slot, action });
            }
            scattered[slot - lo] = action;
        }
        Ok(scattered)
    }
}

impl VecEnvPool {
    pub(super) fn require_unscheduled(&self) -> Result<(), EnvError> {
        if self.schedule.is_some() {
            return Err(EnvError::InvalidArg(
                "use ticketed calls on a scheduled pool",
            ));
        }
        Ok(())
    }

    /// Freeze one policy identifier per global slot and seat. Reconfigure
    /// only before the first batch or after reset_all and all releases.
    pub fn configure_batches(
        &mut self,
        policies: &[[u64; 2]],
        row_multiple: u32,
        buffers: u32,
    ) -> Result<(), EnvError> {
        if self.groups.iter().any(|g| g.state != GroupState::Idle)
            || self
                .schedule
                .as_ref()
                .is_some_and(|s| s.started || !s.leases.is_empty())
        {
            return Err(EnvError::Busy);
        }
        let n = self.n_slots();
        if n != policies.len()
            || buffers == 0
            || row_multiple == 0
            || n > i32::MAX as usize
            || (n as u32)
                .div_ceil(row_multiple)
                .checked_mul(row_multiple)
                .is_none()
        {
            return Err(EnvError::InvalidArg("invalid policy schedule or padding"));
        }
        self.schedule = Some(Box::new(Schedule {
            policies: policies.into(),
            episodes: vec![0; n],
            multiple: row_multiple,
            buffers,
            leases: Vec::new(),
            groups: Default::default(),
            started: false,
        }));
        Ok(())
    }

    fn schedule(&self) -> Result<&Schedule, EnvError> {
        self.schedule
            .as_deref()
            .ok_or(EnvError::InvalidArg("batching is not configured"))
    }

    fn next_batch(&self, id: i32, buffer: u32) -> Result<(usize, u64), EnvError> {
        // Cross-pool and post-destroy tickets cannot silently match a new handle.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let gi = self.group_index(id)?;
        let s = self.schedule()?;
        self.check_healthy(gi)?;
        if buffer >= s.buffers {
            return Err(EnvError::InvalidArg("batch buffer out of range"));
        }
        if s.groups[gi].pending.is_some() || s.leases.iter().any(|&(b, _)| b == buffer) {
            return Err(EnvError::Busy);
        }
        let ticket = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |t| t.checked_add(1))
            .map_err(|_| EnvError::InvalidArg("ticket space exhausted"))?;
        Ok((gi, ticket))
    }

    /// Encode an initial or reset group, or retry a short output buffer.
    pub fn batch_encode(
        &mut self,
        id: i32,
        buffer: u32,
        out: &mut OutView<'_>,
    ) -> Result<ScheduledBatch<'_>, EnvError> {
        let (gi, ticket) = self.next_batch(id, buffer)?;
        let meta = self.encode_inner(gi, out)?;
        Ok(self
            .schedule
            .as_mut()
            .unwrap()
            .publish(gi, buffer, ticket, meta))
    }

    /// Submit one column per real row, in packed order. Refill ids are global.
    /// Validation failure leaves this ticket actionable. Success consumes it.
    pub fn batch_submit(
        &mut self,
        id: i32,
        ticket: u64,
        inputs: &StepInputs<'_>,
    ) -> Result<(), EnvError> {
        let gi = self.group_index(id)?;
        let g = &self.groups[gi];
        if g.state != GroupState::Idle {
            return Err(EnvError::Busy);
        }
        self.check_healthy(gi)?;
        if self.schedule()?.groups[gi].pending != Some(ticket) {
            return Err(EnvError::InvalidArg("stale batch ticket"));
        }
        let step = self.validate_and_copy(gi, inputs, g.hi - g.lo)?;
        self.schedule.as_mut().unwrap().invalidate(gi);
        self.after_step_invalidate(gi, &step);
        self.dispatch_run(gi, Some(Arc::new(step)), true);
        Ok(())
    }

    /// A busy buffer leaves the submit in flight. BufferTooSmall commits the
    /// step and finished games without issuing a ticket. Retry batch_encode.
    pub fn batch_wait(
        &mut self,
        id: i32,
        buffer: u32,
        finished: &mut Vec<FinishedGame>,
        out: &mut OutView<'_>,
    ) -> Result<ScheduledBatch<'_>, EnvError> {
        let (gi, ticket) = self.next_batch(id, buffer)?;
        let g = &self.groups[gi];
        out.check_layout(&self.shared.schema, g.hi - g.lo, self.config().ctde_priv)?;
        let meta = self.wait_inner(gi, finished, out)?;
        Ok(self
            .schedule
            .as_mut()
            .unwrap()
            .publish(gi, buffer, ticket, meta))
    }

    /// Build an inference plan from the indicated ready host buffers. A zero
    /// ticket omits that lane. A one-group pool uses [ticket, 0]. Consecutive
    /// rows in each range can go straight to device memory in lane order.
    pub fn inference_batches(
        &self,
        tickets: [u64; 2],
    ) -> Result<impl Iterator<Item = InferenceBatch> + '_, EnvError> {
        let s = self.schedule()?;
        if tickets == [0, 0] {
            return Err(EnvError::InvalidArg("no batch tickets"));
        }
        let mut parts: [&[PolicySpan]; 2] = [&[]; 2];
        for (i, ticket) in tickets.into_iter().enumerate() {
            if ticket == 0 {
                continue;
            }
            let group = &s.groups[i];
            if group.pending != Some(ticket) || !s.leases.iter().any(|&(_, t)| t == ticket) {
                return Err(EnvError::InvalidArg(
                    "batch is not pending and leased in this lane",
                ));
            }
            parts[i] = &group.spans;
        }
        // Two sorted runs. This moves descriptors only, with no host repack.
        Ok(std::iter::from_fn(move || {
            let policy = parts
                .iter()
                .filter_map(|p| p.first().map(|v| v.policy))
                .min()?;
            let mut batch = InferenceBatch {
                policy,
                ..Default::default()
            };
            for (i, part) in parts.iter_mut().enumerate() {
                if let Some((span, tail)) = part.split_first()
                    && span.policy == policy
                {
                    batch.first_row[i] = span.first_row;
                    batch.rows[i] = span.rows;
                    batch.seq_len = batch.seq_len.max(span.seq_len);
                    *part = tail;
                }
            }
            let rows = batch.rows[0] + batch.rows[1];
            batch.padded_rows = rows.div_ceil(s.multiple) * s.multiple;
            Some(batch)
        }))
    }

    /// Nonblocking readiness for a submitted group. Stage worker replies only.
    /// The subsequent wait still commits outcomes and reports worker failures.
    pub fn batch_ready(&mut self, id: i32) -> Result<bool, EnvError> {
        use std::sync::mpsc::TryRecvError;
        self.schedule()?;
        let gi = self.group_index(id)?;
        self.check_healthy(gi)?;
        let group = &mut self.groups[gi];
        let rx = group
            .rx
            .as_ref()
            .ok_or(EnvError::InvalidArg("no in-flight batch"))?;
        while group.arrived.len() < self.workers.len() {
            match rx.try_recv() {
                Ok(reply) => group.arrived.push(reply),
                Err(TryRecvError::Empty) => return Ok(false),
                Err(TryRecvError::Disconnected) => break,
            }
        }
        Ok(true)
    }

    /// Call only after all readers of this host buffer (including DMA) finish.
    /// Action submission may happen before or after release.
    pub fn release_batch(&mut self, ticket: u64) -> Result<(), EnvError> {
        let leases = &mut self
            .schedule
            .as_mut()
            .ok_or(EnvError::InvalidArg("batching is not configured"))?
            .leases;
        let i = leases
            .iter()
            .position(|&(_, t)| t == ticket)
            .ok_or(EnvError::InvalidArg("unknown batch lease"))?;
        leases.swap_remove(i);
        Ok(())
    }
}
