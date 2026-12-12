//! Checked address ranges for one foreign call. Allocation provenance and actual
//! allocation size must be guaranteed by the caller, as with any pointer + count ABI.
use crate::{Error, Result, invalid};
use std::{
    marker::PhantomData,
    mem::{align_of, size_of},
    ops::Range,
    ptr::NonNull,
    slice,
};

pub(crate) fn product(a: usize, b: usize) -> Result<usize> {
    a.checked_mul(b).ok_or(invalid("element count overflow"))
}

#[derive(Default, Clone)]
pub(crate) struct Ranges(Vec<(Range<usize>, bool)>);
impl Ranges {
    pub fn mark(&self) -> usize {
        self.0.len()
    }
    pub fn outputs_since(&self, mark: usize) -> Self {
        Self(self.0[mark..].iter().filter(|(_, w)| *w).cloned().collect())
    }
    pub(crate) fn include(&mut self, other: &Self) -> Result<()> {
        for (r, write) in &other.0 {
            self.add(r.clone(), *write)?;
        }
        Ok(())
    }
    fn add(&mut self, r: Range<usize>, write: bool) -> Result<()> {
        if self
            .0
            .iter()
            .any(|(s, w)| (write || *w) && r.start < s.end && s.start < r.end)
        {
            return Err(invalid("overlapping buffers"));
        }
        self.0.push((r, write));
        Ok(())
    }
}

// 'a bounds the lifetime of validated caller inputs. Outputs are single-use
// capabilities, including those retained across async submit/wait.
pub(crate) struct Guard<'a> {
    pub ranges: Ranges,
    life: PhantomData<&'a ()>,
}
impl<'a> Guard<'a> {
    /// Safety: nonempty ranges must lie in live single allocations of their
    /// advertised lengths with appropriate read/write access and initialization.
    pub(crate) unsafe fn new() -> Self {
        Self {
            ranges: Ranges::default(),
            life: PhantomData,
        }
    }

    fn check<T>(&mut self, p: *const T, n: usize, write: bool) -> Result<()> {
        if n == 0 {
            return Ok(());
        }
        let size = product(n, size_of::<T>())?;
        if p.is_null() || !p.addr().is_multiple_of(align_of::<T>()) || size > isize::MAX as usize {
            return Err(invalid("invalid pointer or extent"));
        }
        let end = p
            .addr()
            .checked_add(size)
            .ok_or(invalid("address overflow"))?;
        self.ranges.add(p.addr()..end, write)
    }
    pub fn read<T: Copy>(&mut self, p: *const T, n: usize) -> Result<&'a [T]> {
        self.check(p, n, false)?;
        if n == 0 {
            return Ok(&[]);
        }
        // SAFETY: call contract supplies readable storage; check validated the range.
        Ok(unsafe { slice::from_raw_parts(p, n) })
    }
    pub fn one<T: Copy + 'a>(&mut self, p: *const T) -> Result<T> {
        Ok(self.read(p, 1)?[0])
    }
    pub fn output<T>(&mut self, p: *mut T, n: usize) -> Result<Output<T>> {
        self.check(p, n, true)?;
        Ok(Output {
            p: if n == 0 {
                NonNull::dangling().as_ptr()
            } else {
                p
            },
            n,
        })
    }
}

pub(crate) struct Output<T> {
    p: *mut T,
    n: usize,
}
// A validated exclusive foreign buffer lease can move between submit and wait.
// Workers never receive it. Its owner must keep the allocation live until wait/destroy.
unsafe impl<T: Send> Send for Output<T> {}
impl<T: Copy> Output<T> {
    pub fn write(self, values: &[T]) -> Result<()> {
        if values.len() > self.n {
            return Err(Error::InvalidArg("output too short"));
        }
        // SAFETY: exclusive checked region, source is internal or disjoint.
        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), self.p, values.len()) };
        Ok(())
    }
    pub fn set(self, value: T) -> Result<()> {
        self.write(&[value])
    }
    /// Used only for initialized numeric tensor buffers, synchronously within
    /// their call/lease lifetime. Consuming the token makes the borrow exclusive.
    unsafe fn tensor<'a>(self) -> &'a mut [T] {
        unsafe { slice::from_raw_parts_mut(self.p, self.n) }
    }
}

use crate::{PrizelineOutMeta, PrizelineOutView};
use prizeline_env::{ArrayBuf, ArrayId, DType, OutMeta, OutView};
enum Array {
    I8(Output<i8>),
    I16(Output<i16>),
    I32(Output<i32>),
    F16(Output<u16>),
    F32(Output<f32>),
}
pub(crate) struct View {
    meta: Output<PrizelineOutMeta>,
    records: Output<i32>,
    slots: Output<i64>,
    seats: Output<i64>,
    counts: Output<i32>,
    arrays: Vec<Array>,
    caps: [u32; 6],
    hand: Option<Output<i32>>,
    prizes: Option<Output<i32>>,
}
impl View {
    pub fn check(
        g: &mut Guard<'_>,
        p: *const PrizelineOutView,
        n: usize,
        privileged: bool,
    ) -> Result<Self> {
        let v = g.one(p)?;
        let mut arrays = Vec::with_capacity(24);
        for id in ArrayId::ALL {
            let wire = id as usize;
            let ptr = v.arrays[wire];
            let len = product(
                product(n, v.array_row_caps[id.family() as usize] as usize)?,
                id.reference_width() as usize,
            )?;
            arrays.push(match id.dtype() {
                DType::I8 => Array::I8(g.output(ptr.cast(), len)?),
                DType::I16 => Array::I16(g.output(ptr.cast(), len)?),
                DType::I32 => Array::I32(g.output(ptr.cast(), len)?),
                DType::F16 => Array::F16(g.output(ptr.cast(), len)?),
                DType::F32 => Array::F32(g.output(ptr.cast(), len)?),
            });
        }
        Ok(Self {
            meta: g.output(v.meta, 1)?,
            records: g.output(v.records_ptr, product(n, 14)?)?,
            slots: g.output(v.active_slots_ptr, n)?,
            seats: g.output(v.acting_seats_ptr, n)?,
            counts: g.output(v.family_count_ptr, product(n, 6)?)?,
            arrays,
            caps: v.array_row_caps,
            hand: if privileged || !v.priv_opp_hand_ptr.is_null() {
                Some(g.output(v.priv_opp_hand_ptr, product(n, 60)?)?)
            } else {
                None
            },
            prizes: if privileged || !v.priv_own_prizes_ptr.is_null() {
                Some(g.output(v.priv_own_prizes_ptr, product(n, 6)?)?)
            } else {
                None
            },
        })
    }
    pub fn encode<R>(self, f: impl FnOnce(&mut OutView<'_>) -> Result<R>) -> Result<R> {
        // SAFETY: all tokens came from one guard, are disjoint, and the ABI
        // requires initialized numeric tensors to stay live until this call ends.
        let mut out = unsafe {
            OutView {
                meta: OutMeta::default(),
                row_caps: self.caps,
                records: self.records.tensor(),
                active_slots: self.slots.tensor(),
                acting_seats: self.seats.tensor(),
                family_count: self.counts.tensor(),
                priv_opp_hand: self.hand.map(|o| o.tensor()),
                priv_own_prizes: self.prizes.map(|o| o.tensor()),
                arrays: self
                    .arrays
                    .into_iter()
                    .map(|a| match a {
                        Array::I8(o) => ArrayBuf::I8(o.tensor()),
                        Array::I16(o) => ArrayBuf::I16(o.tensor()),
                        Array::I32(o) => ArrayBuf::I32(o.tensor()),
                        Array::F16(o) => ArrayBuf::F16(o.tensor()),
                        Array::F32(o) => ArrayBuf::F32(o.tensor()),
                    })
                    .collect(),
            }
        };
        let result = f(&mut out);
        if !matches!(&result, Ok(_) | Err(Error::BufferTooSmall { .. })) {
            return result;
        }
        let m = out.meta;
        self.meta.set(PrizelineOutMeta {
            active_count: m.active_count,
            seq_len: m.seq_len,
            req_cap: m.req_cap,
            actual_cap: m.actual_cap,
        })?;
        result
    }
}
