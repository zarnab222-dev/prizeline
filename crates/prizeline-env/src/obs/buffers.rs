//! Caller-owned output views, owned backing buffers, non-truncating batch
//! assembly, and IEEE-754 binary16 conversion.

use prizeline_core::Seat;

use crate::EnvError;
use crate::schema::{ArrayId, DType, Family, ResolvedSchema};

use super::{Cells, EncodedObs, rec};

/// CTDE bag widths (`opp_hand[B, 60]`, `own_prizes[B, 6]`).
pub const PRIV_HAND_WIDTH: usize = 60;
pub const PRIV_PRIZE_WIDTH: usize = 6;

// ---------------------------------------------------------------------------
// Output views and owned buffers.
// ---------------------------------------------------------------------------

/// Per-call output metadata (`req_cap` / `actual_cap` indexed by `Family`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OutMeta {
    pub active_count: u32,
    pub seq_len: u32,
    pub req_cap: [u32; 6],
    pub actual_cap: [u32; 6],
}

/// One typed caller-owned data array, laid out `[batch_cap, row_cap, width]`.
#[derive(Debug)]
pub enum ArrayBuf<'a> {
    I8(&'a mut [i8]),
    I16(&'a mut [i16]),
    I32(&'a mut [i32]),
    F16(&'a mut [u16]),
    F32(&'a mut [f32]),
}

impl ArrayBuf<'_> {
    fn len(&self) -> usize {
        match self {
            ArrayBuf::I8(s) => s.len(),
            ArrayBuf::I16(s) => s.len(),
            ArrayBuf::I32(s) => s.len(),
            ArrayBuf::F16(s) => s.len(),
            ArrayBuf::F32(s) => s.len(),
        }
    }

    fn dtype(&self) -> DType {
        match self {
            ArrayBuf::I8(_) => DType::I8,
            ArrayBuf::I16(_) => DType::I16,
            ArrayBuf::I32(_) => DType::I32,
            ArrayBuf::F16(_) => DType::F16,
            ArrayBuf::F32(_) => DType::F32,
        }
    }

    fn zero(&mut self, range: core::ops::Range<usize>) {
        match self {
            ArrayBuf::I8(s) => s[range].fill(0),
            ArrayBuf::I16(s) => s[range].fill(0),
            ArrayBuf::I32(s) => s[range].fill(0),
            ArrayBuf::F16(s) => s[range].fill(0),
            ArrayBuf::F32(s) => s[range].fill(0.0),
        }
    }

    /// Write widened cells at `at`, narrowing to the wire dtype; returns the
    /// number of cells written.
    fn copy_from(&mut self, at: usize, cells: &Cells) -> usize {
        match (self, cells) {
            (ArrayBuf::I8(s), Cells::Int(c)) => {
                for (d, &v) in s[at..at + c.len()].iter_mut().zip(c) {
                    *d = v.clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8;
                }
                c.len()
            }
            (ArrayBuf::I16(s), Cells::Int(c)) => {
                for (d, &v) in s[at..at + c.len()].iter_mut().zip(c) {
                    *d = v.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                }
                c.len()
            }
            (ArrayBuf::I32(s), Cells::Int(c)) => {
                s[at..at + c.len()].copy_from_slice(c);
                c.len()
            }
            (ArrayBuf::F16(s), Cells::Float(c)) => {
                for (d, &v) in s[at..at + c.len()].iter_mut().zip(c) {
                    *d = f32_to_f16_bits(v);
                }
                c.len()
            }
            (ArrayBuf::F32(s), Cells::Float(c)) => {
                s[at..at + c.len()].copy_from_slice(c);
                c.len()
            }
            _ => unreachable!("dtype checked at view validation"),
        }
    }

    /// Copy `n` already-narrowed cells starting at `src` of the slab's
    /// same-dtype buffer to `at`.
    fn copy_packed(&mut self, at: usize, slab: &PackedSlab, src: usize, n: usize) {
        match self {
            ArrayBuf::I8(s) => s[at..at + n].copy_from_slice(&slab.i8s[src..src + n]),
            ArrayBuf::I16(s) => s[at..at + n].copy_from_slice(&slab.i16s[src..src + n]),
            ArrayBuf::I32(s) => s[at..at + n].copy_from_slice(&slab.i32s[src..src + n]),
            ArrayBuf::F16(s) => s[at..at + n].copy_from_slice(&slab.f16s[src..src + n]),
            ArrayBuf::F32(s) => s[at..at + n].copy_from_slice(&slab.f32s[src..src + n]),
        }
    }
}

// ---------------------------------------------------------------------------
// Native-dtype encode slab.
// ---------------------------------------------------------------------------

/// Reusable native wire-dtype cell storage shared by many encoded decisions.
/// Cells are narrowed (clamped / rounded to binary16) at write time, so
/// assembly is a plain slice copy.
#[derive(Debug, Clone, Default)]
pub(crate) struct PackedSlab {
    pub i8s: Vec<i8>,
    pub i16s: Vec<i16>,
    pub i32s: Vec<i32>,
    pub f16s: Vec<u16>,
    pub f32s: Vec<f32>,
}

impl PackedSlab {
    /// Drop every decision (capacity is kept).
    pub fn clear(&mut self) {
        self.i8s.clear();
        self.i16s.clear();
        self.i32s.clear();
        self.f16s.clear();
        self.f32s.clear();
    }

    /// Append `n` zero cells to `dtype`'s buffer; returns their start offset.
    pub(super) fn grow(&mut self, dtype: DType, n: usize) -> usize {
        fn grow<T: Copy>(v: &mut Vec<T>, n: usize, zero: T) -> usize {
            let at = v.len();
            v.resize(at + n, zero);
            at
        }
        match dtype {
            DType::I8 => grow(&mut self.i8s, n, 0),
            DType::I16 => grow(&mut self.i16s, n, 0),
            DType::I32 => grow(&mut self.i32s, n, 0),
            DType::F16 => grow(&mut self.f16s, n, 0),
            DType::F32 => grow(&mut self.f32s, n, 0.0),
        }
    }
}

/// One decision encoded into a `PackedSlab`: row counts plus the start offset
/// of each array (indexed by `ArrayId`) within the slab's same-dtype buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PackedObs {
    pub counts: [u32; 6],
    pub native_seq_rows: u32,
    pub off: [u32; ArrayId::COUNT],
}

/// Borrowed encoded decision in either storage form.
#[derive(Clone, Copy)]
pub(crate) enum ObsSrc<'a> {
    Wide(&'a EncodedObs),
    Packed(&'a PackedObs, &'a PackedSlab),
}

impl ObsSrc<'_> {
    fn counts(&self) -> &[u32; 6] {
        match self {
            ObsSrc::Wide(o) => &o.counts,
            ObsSrc::Packed(p, _) => &p.counts,
        }
    }

    fn seq_rows(&self) -> u32 {
        match self {
            ObsSrc::Wide(o) => o.seq_rows(),
            ObsSrc::Packed(p, _) => super::seq_rows(&p.counts, p.native_seq_rows),
        }
    }
}

/// Caller-owned output view for one lane group (`n` = group slot count).
#[derive(Debug)]
pub struct OutView<'a> {
    /// `[n, 14]`.
    pub records: &'a mut [i32],
    /// `[n]` (first `active_count` valid): global slot ids.
    pub active_slots: &'a mut [i64],
    /// `[n]` (first `active_count` valid): acting seat per batch row.
    pub acting_seats: &'a mut [i64],
    /// `[n, 6]`.
    pub family_count: &'a mut [i32],
    /// Indexed by `ArrayId`, each `[n, row_caps[family], width]`.
    pub arrays: Vec<ArrayBuf<'a>>,
    pub row_caps: [u32; 6],
    /// `[n, 60]`, written when the pool packs CTDE bags.
    pub priv_opp_hand: Option<&'a mut [i32]>,
    /// `[n, 6]`.
    pub priv_own_prizes: Option<&'a mut [i32]>,
    pub meta: OutMeta,
}

/// Owned backing storage for an `OutView` (tests, benches, safe callers).
#[derive(Debug, Clone, PartialEq)]
pub struct OutBuffers {
    pub n: usize,
    pub records: Vec<i32>,
    pub active_slots: Vec<i64>,
    pub acting_seats: Vec<i64>,
    pub family_count: Vec<i32>,
    pub i8s: Vec<Vec<i8>>,
    pub i16s: Vec<Vec<i16>>,
    pub i32s: Vec<Vec<i32>>,
    pub f16s: Vec<Vec<u16>>,
    pub f32s: Vec<Vec<f32>>,
    pub row_caps: [u32; 6],
    pub widths: [u16; ArrayId::COUNT],
    pub priv_opp_hand: Option<Vec<i32>>,
    pub priv_own_prizes: Option<Vec<i32>>,
    pub meta: OutMeta,
}

impl OutBuffers {
    pub fn new(
        widths: [u16; ArrayId::COUNT],
        n: usize,
        row_caps: [u32; 6],
        with_priv: bool,
    ) -> Self {
        let mut out = Self {
            n,
            records: vec![0; n * rec::WIDTH],
            active_slots: vec![0; n],
            acting_seats: vec![0; n],
            family_count: vec![0; n * Family::COUNT],
            i8s: Vec::new(),
            i16s: Vec::new(),
            i32s: Vec::new(),
            f16s: Vec::new(),
            f32s: Vec::new(),
            row_caps,
            widths,
            priv_opp_hand: with_priv.then(|| vec![0; n * PRIV_HAND_WIDTH]),
            priv_own_prizes: with_priv.then(|| vec![0; n * PRIV_PRIZE_WIDTH]),
            meta: OutMeta::default(),
        };
        for a in ArrayId::ALL {
            let len = n * row_caps[a.family() as usize] as usize * widths[a as usize] as usize;
            match a.dtype() {
                DType::I8 => out.i8s.push(vec![0; len]),
                DType::I16 => out.i16s.push(vec![0; len]),
                DType::I32 => out.i32s.push(vec![0; len]),
                DType::F16 => out.f16s.push(vec![0; len]),
                DType::F32 => out.f32s.push(vec![0.0; len]),
            }
        }
        out
    }

    /// Borrow as an `OutView`.
    pub fn view(&mut self) -> OutView<'_> {
        let mut i8s = self.i8s.iter_mut();
        let mut i16s = self.i16s.iter_mut();
        let mut i32s = self.i32s.iter_mut();
        let mut f16s = self.f16s.iter_mut();
        let mut f32s = self.f32s.iter_mut();
        let arrays = ArrayId::ALL
            .iter()
            .map(|a| match a.dtype() {
                DType::I8 => ArrayBuf::I8(i8s.next().expect("i8 array")),
                DType::I16 => ArrayBuf::I16(i16s.next().expect("i16 array")),
                DType::I32 => ArrayBuf::I32(i32s.next().expect("i32 array")),
                DType::F16 => ArrayBuf::F16(f16s.next().expect("f16 array")),
                DType::F32 => ArrayBuf::F32(f32s.next().expect("f32 array")),
            })
            .collect();
        OutView {
            records: &mut self.records,
            active_slots: &mut self.active_slots,
            acting_seats: &mut self.acting_seats,
            family_count: &mut self.family_count,
            arrays,
            row_caps: self.row_caps,
            priv_opp_hand: self.priv_opp_hand.as_deref_mut(),
            priv_own_prizes: self.priv_own_prizes.as_deref_mut(),
            meta: self.meta,
        }
    }

    /// Commit a view's returned metadata back into the owned buffers.
    pub fn take_meta(&mut self, meta: OutMeta) {
        self.meta = meta;
    }

    /// Typed read of one cell (as `f64`) for tests: `[b, row, col]` of `arr`.
    pub fn cell(&self, arr: ArrayId, b: usize, row: usize, col: usize) -> f64 {
        let w = self.widths[arr as usize] as usize;
        let cap = self.row_caps[arr.family() as usize] as usize;
        let idx = (b * cap + row) * w + col;
        let pos = ArrayId::ALL[..arr as usize]
            .iter()
            .filter(|x| x.dtype() == arr.dtype())
            .count();
        match arr.dtype() {
            DType::I8 => f64::from(self.i8s[pos][idx]),
            DType::I16 => f64::from(self.i16s[pos][idx]),
            DType::I32 => f64::from(self.i32s[pos][idx]),
            DType::F16 => f64::from(f16_bits_to_f32(self.f16s[pos][idx])),
            DType::F32 => f64::from(self.f32s[pos][idx]),
        }
    }

    /// Record row of group-local slot `local`.
    pub fn record(&self, local: usize) -> [i32; rec::WIDTH] {
        let mut r = [0; rec::WIDTH];
        r.copy_from_slice(&self.records[local * rec::WIDTH..(local + 1) * rec::WIDTH]);
        r
    }

    /// Layout-independent digest of batch row `b`: acting seat, family counts,
    /// and every array's first `count` rows (padding excluded). Identical
    /// decisions hash identically regardless of batch position or group split.
    pub fn row_digest(&self, b: usize) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        let mut eat = |v: i64| {
            for x in v.to_le_bytes() {
                h ^= u64::from(x);
                h = h.wrapping_mul(0x0000_0100_0000_01B3);
            }
        };
        eat(self.acting_seats[b]);
        let counts = &self.family_count[b * Family::COUNT..(b + 1) * Family::COUNT];
        for &c in counts {
            eat(i64::from(c));
        }
        let mut pos = [0usize; 5];
        for a in ArrayId::ALL {
            let dt = a.dtype() as usize;
            let k = pos[dt];
            pos[dt] += 1;
            let w = self.widths[a as usize] as usize;
            let cap = self.row_caps[a.family() as usize] as usize;
            let rows = counts[a.family() as usize] as usize;
            let range = b * cap * w..(b * cap + rows) * w;
            match a.dtype() {
                DType::I8 => self.i8s[k][range].iter().for_each(|&v| eat(i64::from(v))),
                DType::I16 => self.i16s[k][range].iter().for_each(|&v| eat(i64::from(v))),
                DType::I32 => self.i32s[k][range].iter().for_each(|&v| eat(i64::from(v))),
                DType::F16 => self.f16s[k][range].iter().for_each(|&v| eat(i64::from(v))),
                DType::F32 => self.f32s[k][range]
                    .iter()
                    .for_each(|&v| eat(i64::from(v.to_bits()))),
            }
        }
        if let (Some(ph), Some(pp)) = (&self.priv_opp_hand, &self.priv_own_prizes) {
            for &v in &ph[b * PRIV_HAND_WIDTH..(b + 1) * PRIV_HAND_WIDTH] {
                eat(i64::from(v));
            }
            for &v in &pp[b * PRIV_PRIZE_WIDTH..(b + 1) * PRIV_PRIZE_WIDTH] {
                eat(i64::from(v));
            }
        }
        h
    }

    /// Order-sensitive FNV-1a over every buffer byte (trace hashing).
    pub fn digest(&self) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        let mut eat = |bytes: &[u8]| {
            for &x in bytes {
                h ^= u64::from(x);
                h = h.wrapping_mul(0x0000_0100_0000_01B3);
            }
        };
        for v in &self.records {
            eat(&v.to_le_bytes());
        }
        for v in self.active_slots.iter().chain(&self.acting_seats) {
            eat(&v.to_le_bytes());
        }
        for v in &self.family_count {
            eat(&v.to_le_bytes());
        }
        for a in &self.i8s {
            for v in a {
                eat(&v.to_le_bytes());
            }
        }
        for a in &self.i16s {
            for v in a {
                eat(&v.to_le_bytes());
            }
        }
        for a in &self.i32s {
            for v in a {
                eat(&v.to_le_bytes());
            }
        }
        for a in &self.f16s {
            for v in a {
                eat(&v.to_le_bytes());
            }
        }
        for a in &self.f32s {
            for v in a {
                eat(&v.to_bits().to_le_bytes());
            }
        }
        for p in [&self.priv_opp_hand, &self.priv_own_prizes].into_iter().flatten() {
            for v in p {
                eat(&v.to_le_bytes());
            }
        }
        eat(&self.meta.active_count.to_le_bytes());
        eat(&self.meta.seq_len.to_le_bytes());
        h
    }
}

/// One slot's record (batch row assigned during assembly).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SlotRecord {
    pub live: i32,
    pub terminal: i32,
    pub winner: i32,
    pub select_player: i32,
    pub option_count: i32,
    pub select_min: i32,
    pub select_max: i32,
    pub turn: i32,
    pub decision_index: i32,
    pub prefix_len: i32,
    pub can_submit: i32,
    pub visible_count: i32,
    pub ordered: i32,
}

// ---------------------------------------------------------------------------
// Non-truncating batch assembly.
// ---------------------------------------------------------------------------

/// One active (decision-pending) slot to place in the batch.
pub(crate) struct ActiveEntry<'a> {
    pub local: usize,
    pub global: usize,
    pub seat: Seat,
    pub obs: ObsSrc<'a>,
    pub priv_bags: Option<&'a ([i32; PRIV_HAND_WIDTH], [i32; PRIV_PRIZE_WIDTH])>,
}

/// Validate a view, compute `req_cap` / `seq_len`, write records, and (only if
/// every family fits) write the batch. Never truncates: on overflow the batch
/// arrays are untouched and `BufferTooSmall` carries `req_cap`.
pub(crate) fn assemble(
    schema: &ResolvedSchema,
    records: &[SlotRecord],
    active: &[ActiveEntry<'_>],
    out: &mut OutView<'_>,
) -> Result<OutMeta, EnvError> {
    let n = records.len();
    if out.records.len() < n * rec::WIDTH
        || out.active_slots.len() < n
        || out.acting_seats.len() < n
        || out.family_count.len() < n * Family::COUNT
        || out.arrays.len() != ArrayId::COUNT
    {
        return Err(EnvError::InvalidArg("out view smaller than group slot count"));
    }
    for (a, buf) in ArrayId::ALL.iter().zip(&out.arrays) {
        let need = n * out.row_caps[a.family() as usize] as usize * schema.width(*a);
        if buf.dtype() != a.dtype() || buf.len() < need {
            return Err(EnvError::InvalidArg("out array dtype or length mismatch"));
        }
    }
    let wants_priv = active.iter().any(|e| e.priv_bags.is_some());
    if wants_priv
        && (out.priv_opp_hand.as_ref().is_none_or(|p| p.len() < n * PRIV_HAND_WIDTH)
            || out.priv_own_prizes.as_ref().is_none_or(|p| p.len() < n * PRIV_PRIZE_WIDTH))
    {
        return Err(EnvError::InvalidArg("ctde priv_bags buffers missing or undersized"));
    }

    let mut req_cap = [0u32; 6];
    let mut max_seq = 0u32;
    for e in active {
        for (f, r) in req_cap.iter_mut().enumerate() {
            *r = (*r).max(e.obs.counts()[f]);
        }
        max_seq = max_seq.max(e.obs.seq_rows());
    }
    let meta = OutMeta {
        active_count: active.len() as u32,
        seq_len: max_seq.div_ceil(16).saturating_mul(16),
        req_cap,
        actual_cap: out.row_caps,
    };
    out.meta = meta;

    for (i, r) in records.iter().enumerate() {
        let row = &mut out.records[i * rec::WIDTH..(i + 1) * rec::WIDTH];
        row[rec::LIVE] = r.live;
        row[rec::TERMINAL] = r.terminal;
        row[rec::WINNER] = r.winner;
        row[rec::SELECT_PLAYER] = r.select_player;
        row[rec::OPTION_COUNT] = r.option_count;
        row[rec::SELECT_MIN] = r.select_min;
        row[rec::SELECT_MAX] = r.select_max;
        row[rec::BATCH_ROW] = -1;
        row[rec::TURN] = r.turn;
        row[rec::DECISION_INDEX] = r.decision_index;
        row[rec::PREFIX_LEN] = r.prefix_len;
        row[rec::CAN_SUBMIT] = r.can_submit;
        row[rec::VISIBLE_COUNT] = r.visible_count;
        row[rec::ORDERED] = r.ordered;
    }
    for (bi, e) in active.iter().enumerate() {
        out.records[e.local * rec::WIDTH + rec::BATCH_ROW] = bi as i32;
    }
    if (0..Family::COUNT).any(|f| req_cap[f] > out.row_caps[f]) {
        return Err(EnvError::BufferTooSmall { req_cap });
    }

    for (bi, e) in active.iter().enumerate() {
        out.active_slots[bi] = e.global as i64;
        out.acting_seats[bi] = e.seat as i64;
        let counts = e.obs.counts();
        for f in 0..Family::COUNT {
            out.family_count[bi * Family::COUNT + f] = counts[f] as i32;
        }
        for (a, buf) in ArrayId::ALL.iter().zip(out.arrays.iter_mut()) {
            let fam = a.family() as usize;
            let cap = out.row_caps[fam] as usize;
            let w = schema.width(*a);
            let base = bi * cap * w;
            // Rows first, then zero only the stale padding tail.
            let written = match e.obs {
                ObsSrc::Wide(o) => buf.copy_from(base, &o.cells[*a as usize]),
                ObsSrc::Packed(p, slab) => {
                    let n = counts[fam] as usize * w;
                    buf.copy_packed(base, slab, p.off[*a as usize] as usize, n);
                    n
                }
            };
            buf.zero(base + written..base + cap * w);
        }
        if let Some((hand, prizes)) = e.priv_bags {
            let ph = out.priv_opp_hand.as_mut().expect("checked");
            ph[bi * PRIV_HAND_WIDTH..(bi + 1) * PRIV_HAND_WIDTH].copy_from_slice(hand);
            let pp = out.priv_own_prizes.as_mut().expect("checked");
            pp[bi * PRIV_PRIZE_WIDTH..(bi + 1) * PRIV_PRIZE_WIDTH].copy_from_slice(prizes);
        }
    }
    Ok(meta)
}

// ---------------------------------------------------------------------------
// IEEE-754 binary16 conversion.
// ---------------------------------------------------------------------------

/// IEEE-754 binary32 -> binary16 bits with round-to-nearest-even.
pub fn f32_to_f16_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let mant = bits & 0x007F_FFFF;
    if exp == 0xFF {
        return sign | 0x7C00 | if mant != 0 { 0x0200 } else { 0 };
    }
    let e = exp - 127 + 15;
    if e >= 0x1F {
        return sign | 0x7C00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        let m = mant | 0x0080_0000;
        let shift = (14 - e) as u32;
        let half = 1u32 << (shift - 1);
        let rounded = m + half - 1 + ((m >> shift) & 1);
        return sign | (rounded >> shift) as u16;
    }
    let m = mant + 0x0000_0FFF + ((mant >> 13) & 1);
    if m & 0x0080_0000 != 0 {
        let e = e + 1;
        if e >= 0x1F {
            return sign | 0x7C00;
        }
        return sign | ((e as u16) << 10);
    }
    sign | ((e as u16) << 10) | ((m >> 13) as u16)
}

/// IEEE-754 binary16 bits -> binary32.
pub fn f16_bits_to_f32(h: u16) -> f32 {
    let sign = u32::from(h & 0x8000) << 16;
    let exp = u32::from((h >> 10) & 0x1F);
    let mant = u32::from(h & 0x03FF);
    let bits = match (exp, mant) {
        (0, 0) => sign,
        (0, _) => {
            // Subnormal: normalize.
            let mut e = 113u32;
            let mut m = mant;
            while m & 0x0400 == 0 {
                m <<= 1;
                e -= 1;
            }
            sign | (e << 23) | ((m & 0x03FF) << 13)
        }
        (0x1F, 0) => sign | 0x7F80_0000,
        (0x1F, _) => sign | 0x7FC0_0000,
        _ => sign | ((exp + 112) << 23) | (mant << 13),
    };
    f32::from_bits(bits)
}
