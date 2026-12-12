//! Narrow C ABI. Handles are opaque and type-checked. Numeric tensors must
//! be initialized, correctly typed allocations with the shape declared by the
//! call. Inputs stay readable for the call. Exclusive outputs stay writable
//! through return (through wait or destroy for asynchronous output leases).
//! Access to a handle is serialized; callers synchronize their shared buffers.
#![allow(unsafe_code)]

mod abi;
pub use abi::*;
mod buffer_guard;
mod config;
mod handles;
use buffer_guard::{Guard, Output, Ranges, View, product};
use handles::{POOLS, REG, SEARCH};
use prizeline_core::FormatConfig;
use prizeline_env::{
    CardCatalog, CardPool, EnvError as Error, FinishedGame, GroupState, SchemaDescriptor, SearchPool,
    SearchVersion, SimulationVersion, StepInputs, VecEnvPool, VocabRemap,
};
use std::{
    ffi::c_void,
    panic::{AssertUnwindSafe, catch_unwind},
};
type Result<T> = std::result::Result<T, Error>;
fn invalid(s: &'static str) -> Error {
    Error::InvalidArg(s)
}
pub const PRIZELINE_OK: i32 = 0;
pub const PRIZELINE_ERR_INVALID_ARG: i32 = -1;
pub const PRIZELINE_ERR_BUFFER_TOO_SMALL: i32 = -2;
pub const PRIZELINE_ERR_BUSY: i32 = -3;
pub const PRIZELINE_ERR_INVALID_ACTION: i32 = -4;
pub const PRIZELINE_ERR_UNSUPPORTED_CARD: i32 = -5;
pub const PRIZELINE_ERR_INVARIANT: i32 = -6;
pub const PRIZELINE_ERR_PANIC: i32 = -7;

// The foreign function calling this must uphold the allocation contract below.
unsafe fn boundary(f: impl FnOnce(&mut Guard<'_>) -> Result<()>) -> i32 {
    match catch_unwind(AssertUnwindSafe(|| f(&mut unsafe { Guard::new() }))) {
        Ok(Ok(())) => PRIZELINE_OK,
        Ok(Err(e)) => e.code(),
        Err(_) => PRIZELINE_ERR_PANIC,
    }
}
struct Pending {
    ranges: Ranges,
    view: View,
    finished: Output<PrizelineFinishedGame>,
}
struct Pool {
    env: VecEnvPool,
    info: PrizelineRuntimeInfo,
    leased: Vec<(u64, Ranges)>,
    plan: Vec<PrizelineInferenceBatch>,
    pending: [Option<Pending>; 2],
    cards: usize,
}
impl Pool {
    fn reserve(&self, g: &mut Guard<'_>) -> Result<()> {
        for p in self.pending.iter().flatten() {
            g.ranges.include(&p.ranges)?
        }
        for (_, ranges) in &self.leased {
            g.ranges.include(ranges)?;
        }
        Ok(())
    }
    fn group(&self, id: i32) -> Result<usize> {
        if self.env.group_state(id)? != GroupState::Idle {
            return Err(Error::Busy);
        }
        let (lo, hi) = self.env.group_range(id)?;
        Ok(hi - lo)
    }
}
struct Search {
    env: SearchPool,
    info: PrizelineRuntimeInfo,
    schema: SchemaDescriptor,
    live_hands: std::collections::HashMap<i64, (u32, Vec<i32>)>,
}

/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_registry_create_standard(out: *mut *mut c_void) -> i32 {
    unsafe {
        boundary(|g| {
            let out = g.output(out, 1)?;
            let compiled = prizeline_cards_standard::compile_standard_card_pool()
                .map_err(|_| invalid("registry compilation failed"))?;
            out.set(REG.insert(CardPool {
                format: FormatConfig::STANDARD_2026_02,
                card_defs: compiled.card_defs,
                predicates:compiled.predicates,
                programs: compiled.programs,
                display_names: compiled.display_names,
            }.into())?)
        })
    }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_registry_destroy(reg: *mut c_void) -> i32 {
    unsafe { boundary(|_g| REG.destroy(reg)) }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_registry_card_count(reg: *mut c_void, out: *mut u32) -> i32 {
    unsafe { boundary(|g| REG.with(reg, |r| g.output(out, 1)?.set(r.card_defs().len() as u32))) }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_registry_resolve_printing(
    reg: *mut c_void,
    set: *const u8,
    n_set: u32,
    number: *const u8,
    n_number: u32,
    out: *mut u16,
) -> i32 {
    unsafe {
        boundary(|g| {
            REG.with(reg, |_| {
                if n_set == 0 || n_number == 0 {
                    return Err(invalid("empty printing"));
                }
                let string = |b: &[u8]| {
                    std::str::from_utf8(b)
                        .map(str::to_owned)
                        .map_err(|_| invalid("invalid printing encoding"))
                };
                let printing = prizeline_cards_standard::PrintingId::new(
                    string(g.read(set, n_set as usize)?)?,
                    string(g.read(number, n_number as usize)?)?,
                );
                let out = g.output(out, 1)?;
                let id = prizeline_cards_standard::resolve_printing(&printing)
                    .ok_or(Error::UnsupportedCard { def_id: u16::MAX })?;
                out.set(u16::try_from(id).map_err(|_| invalid("too many definitions"))?)
            })
        })
    }
}

/// Return the bitmask of `named_group_bit` values declared by `def_id`'s abilities and triggers
/// (for populating `PrizelineLiveMainHistoryC::ability_group_used`), or `0` if none.
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_registry_ability_group_mask(
    reg: *mut c_void,
    def_id: u16,
    out_mask: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            REG.with(reg, |r| {
                let out = g.output(out_mask, 1)?;
                let def = r
                    .card_defs()
                    .get(usize::from(def_id))
                    .ok_or(Error::UnsupportedCard { def_id })?;
                let mut mask = 0u32;
                if let Some(ab) = &def.ability
                    && let Some(bit) = ab.named_group_bit
                    && bit < 32
                {
                    mask |= 1u32 << bit;
                }
                if let Some(tr) = &def.trigger
                    && let Some(bit) = tr.named_group_bit
                    && bit < 32
                {
                    mask |= 1u32 << bit;
                }
                out.set(mask)
            })
        })
    }
}

/// Highest supported trajectory contract. Unversioned constructors always use v1.
#[unsafe(no_mangle)]
pub extern "C" fn prizeline_simulation_version() -> u32 {
    SimulationVersion::V2 as u32
}

fn version(raw: u32) -> Result<SimulationVersion> {
    match raw {
        1 => Ok(SimulationVersion::Legacy),
        2 => Ok(SimulationVersion::V2),
        _ => Err(invalid("unsupported simulation version")),
    }
}

fn create<R>(
    g: &mut Guard<'_>,
    reg: *mut c_void,
    cfg: *const PrizelinePoolConfigC,
    schema: *const PrizelineSchemaDescriptorC,
    scales: (*const f32, u32),
    vocab: *const PrizelineVocabMapC,
    make: impl FnOnce(CardCatalog, SchemaDescriptor, VocabRemap, prizeline_env::PoolConfig) -> Result<R>,
) -> Result<R> {
    REG.with(reg, |r| {
        let cfg = config::config(g.one(cfg)?)?;
        let schema = config::schema_with_scales(g, schema, scales.0, scales.1)?;
        let vocab = config::vocab(g, vocab, r.card_defs().len())?;
        make(r.clone(), schema, vocab, cfg)
    })
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_create(
    reg: *mut c_void,
    cfg: *const PrizelinePoolConfigC,
    schema: *const PrizelineSchemaDescriptorC,
    vocab: *const PrizelineVocabMapC,
    out: *mut *mut c_void,
) -> i32 {
    unsafe { prizeline_pool_create_scaled(reg, cfg, schema, std::ptr::null(), 0, vocab, out) }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_create_scaled(
    reg: *mut c_void,
    cfg: *const PrizelinePoolConfigC,
    schema: *const PrizelineSchemaDescriptorC,
    scales_ptr: *const f32,
    n_scales: u32,
    vocab: *const PrizelineVocabMapC,
    out: *mut *mut c_void,
) -> i32 {
    unsafe { prizeline_pool_create_versioned(reg, cfg, schema, scales_ptr, n_scales, vocab, 1, out) }
}

/// # Safety
/// Same buffer requirements as `prizeline_pool_create_scaled`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_create_versioned(
    reg: *mut c_void,
    cfg: *const PrizelinePoolConfigC,
    schema: *const PrizelineSchemaDescriptorC,
    scales_ptr: *const f32,
    n_scales: u32,
    vocab: *const PrizelineVocabMapC,
    simulation_version: u32,
    out: *mut *mut c_void,
) -> i32 {
    unsafe {
        boundary(|g| {
            let version = version(simulation_version)?;
            let out = g.output(out, 1)?;
            out.set(create(g, reg, cfg, schema, (scales_ptr, n_scales), vocab, |r, s, v, c| {
                let cards = r.match_cards();
                POOLS.insert(Pool {
                    info: PrizelineRuntimeInfo::new(&r, &s, &v, c, version, None),
                    leased: Vec::new(),
                    plan: Vec::new(),
                    env: VecEnvPool::new_versioned(r, s, v, c, version)?,
                    pending: [None, None],
                    cards,
                })
            })?)
        })
    }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_create(
    reg: *mut c_void,
    cfg: *const PrizelinePoolConfigC,
    schema: *const PrizelineSchemaDescriptorC,
    vocab: *const PrizelineVocabMapC,
    out: *mut *mut c_void,
) -> i32 {
    unsafe { prizeline_search_create_scaled(reg, cfg, schema, std::ptr::null(), 0, vocab, out) }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_create_scaled(
    reg: *mut c_void,
    cfg: *const PrizelinePoolConfigC,
    schema: *const PrizelineSchemaDescriptorC,
    scales_ptr: *const f32,
    n_scales: u32,
    vocab: *const PrizelineVocabMapC,
    out: *mut *mut c_void,
) -> i32 {
    unsafe { prizeline_search_create_versioned(reg, cfg, schema, scales_ptr, n_scales, vocab, 1, out) }
}

/// # Safety
/// Same buffer requirements as `prizeline_search_create_scaled`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_create_versioned(
    reg: *mut c_void,
    cfg: *const PrizelinePoolConfigC,
    schema: *const PrizelineSchemaDescriptorC,
    scales_ptr: *const f32,
    n_scales: u32,
    vocab: *const PrizelineVocabMapC,
    search_version: u32,
    out: *mut *mut c_void,
) -> i32 {
    unsafe {
        boundary(|g| {
            let version = match search_version {
                0x1_0001 => SearchVersion::LegacyEpisodeClock,
                raw => version(raw)?.into(),
            };
            let out = g.output(out, 1)?;
            out.set(create(g, reg, cfg, schema, (scales_ptr, n_scales), vocab, |r, s, v, c| {
                SEARCH.insert(Search {
                    info: PrizelineRuntimeInfo::new(&r, &s, &v, c, version.simulation(), Some(version)),
                    env: SearchPool::new_versioned(
                        r,
                        s.clone(),
                        v,
                        c.adapter,
                        c.obs_mode,
                        c.n_workers,
                        version,
                    )?,
                    schema: s,
                    live_hands: Default::default(),
                })
            })?)
        })
    }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_destroy(pool: *mut c_void) -> i32 {
    unsafe { boundary(|_g| POOLS.destroy(pool)) }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_destroy(search: *mut c_void) -> i32 {
    unsafe { boundary(|_g| SEARCH.destroy(search)) }
}

mod info;
pub use info::*;
mod pool;
pub use pool::*;
mod search;
pub use search::*;
mod snapshot;
pub use snapshot::prizeline_pool_snapshot_json;

#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod tests;
