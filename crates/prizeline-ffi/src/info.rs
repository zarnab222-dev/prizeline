//! Explicit ABI, effective inputs, and terminal causes. Fingerprints detect
//! mismatched handles within a build. Pin external artifact hashes separately.
use super::*;
use prizeline_env::{ActionAdapter, ObsMode, PoolConfig};
use std::hash::{DefaultHasher, Hash, Hasher};

#[unsafe(no_mangle)]
pub extern "C" fn prizeline_abi_version() -> u32 {
    2
}

fn fingerprint(value: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

impl PrizelineRuntimeInfo {
    pub(super) fn new(
        cards: &CardCatalog,
        schema: &SchemaDescriptor,
        vocab: &VocabRemap,
        config: PoolConfig,
        version: SimulationVersion,
        search: Option<SearchVersion>,
    ) -> Self {
        let mut info = Self {
            catalog_fingerprint: cards.fingerprint(),
            schema_fingerprint: fingerprint(schema),
            vocab_fingerprint: fingerprint(vocab),
            abi_version: prizeline_abi_version(),
            simulation_version: version as u32,
            search_version: search.map_or(0, |v| v as u32),
            n_defs: cards.card_defs().len() as u32,
            n_workers: config.n_workers as u32,
            action_adapter: u32::from(config.adapter == ActionAdapter::DittoCompat),
            ..Self::default()
        };
        if search.is_none() {
            info.n_slots = config.n_slots as u32;
            info.n_groups = u32::from(config.n_groups);
            info.ctde_priv = u32::from(config.ctde_priv);
            info.decision_limit = config.decision_limit;
            info.max_turns = u32::from(config.max_turns);
        }
        if let ObsMode::ServedLiveMasked(m) = config.obs_mode {
            info.obs_mode = 1;
            info.mask_flags = u32::from(m.mask_flags)
                | (u32::from(m.selection_context) << 8)
                | (u32::from(m.damage_budget) << 9);
            // config::config normalizes this to a 2^31 denominator.
            info.unknown_rate_q31 = m.unknown_opponent_rate.0;
        }
        info
    }

    fn write(self, g: &mut Guard<'_>, out: *mut Self, bytes: u32) -> Result<()> {
        if (bytes as usize) < size_of::<Self>() {
            return Err(invalid("runtime info buffer too small"));
        }
        g.output(out, 1)?.set(self)
    }
}

/// # Safety
/// `info` points to writable, aligned storage of at least `bytes` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_info(
    pool: *mut c_void,
    info: *mut PrizelineRuntimeInfo,
    bytes: u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                p.reserve(g)?;
                p.info.write(g, info, bytes)
            })
        })
    }
}

/// # Safety
/// `info` points to writable, aligned storage of at least `bytes` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_info(
    search: *mut c_void,
    info: *mut PrizelineRuntimeInfo,
    bytes: u32,
) -> i32 {
    unsafe { boundary(|g| SEARCH.with(search, |s| s.info.write(g, info, bytes))) }
}

/// # Safety
/// `reason` must be writable. Read the completed slot before resetting it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_terminal_reason(
    pool: *mut c_void,
    slot: u32,
    reason: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                p.reserve(g)?;
                g.output(reason, 1)?
                    .set(p.env.terminal_reason(slot as usize)? as u32)
            })
        })
    }
}

/// # Safety
/// `reason` must be writable for one u32.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_terminal_reason(
    search: *mut c_void,
    node: i64,
    reason: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            SEARCH.with(search, |s| {
                g.output(reason, 1)?
                    .set(s.env.terminal_reason(node)? as u32)
            })
        })
    }
}
