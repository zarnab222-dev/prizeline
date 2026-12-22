use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineFieldSlotSpecC {
    pub semantic_field: u16,
    pub array_id: u8,
    pub _pad: u8,
    pub col_idx: u16,
    pub valid_col_idx: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineStaticZeroGroupC {
    pub mask_flag: u8,
    pub array_id: u8,
    pub token_filter: i16,
    pub cols_ptr: *const u16,
    pub cols_len: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineSchemaDescriptorC {
    pub zone_codes: [i32; 9],
    pub area_codes: [i32; 12],
    pub f5_tokens: [i32; 8],
    pub selection_contexts: [i32; 8],
    pub recon_context: i32,
    pub text_prompt_types: [i32; 2],
    pub f4_types: [i32; 18],
    pub token_family_order: [i32; 5],
    pub f4_eligible_col: i32,
    pub recon_directive_ext_id: i32,
    pub energy_fetch_attach_ext_id: i32,
    pub card_only_reparent_ext_id: i32,
    pub field_slots_ptr: *const PrizelineFieldSlotSpecC,
    pub field_slots_len: u32,
    pub static_zero_groups_ptr: *const PrizelineStaticZeroGroupC,
    pub static_zero_groups_len: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineCardObsMetaC {
    pub supertype: u8,
    pub stage: u8,
    pub element: u8,
    pub base_retreat: u8,
    pub max_hp: u16,
    pub prize_value: u8,
    pub rule_box: u8,
    pub tera: u8,
    pub ace_spec: u8,
    pub energy_provides: u16,
    pub energy_amount: u8,
    pub trainer_kind: u8,
    pub _pad: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineVocabMapC {
    pub card_def_to_ext_ptr: *const i32,
    pub n_defs: u32,
    pub attack_by_ext_keys_ptr: *const i32,
    pub attack_by_ext_vals_ptr: *const i32,
    pub n_ext_attacks: u32,
    pub card_meta_ptr: *const PrizelineCardObsMetaC,
    pub n_card_meta: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineOutMeta {
    pub active_count: u32,
    pub seq_len: u32,
    pub req_cap: [u32; 6],
    pub actual_cap: [u32; 6],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineOutView {
    pub meta: *mut PrizelineOutMeta,
    pub records_ptr: *mut i32,
    pub active_slots_ptr: *mut i64,
    pub acting_seats_ptr: *mut i64,
    pub family_count_ptr: *mut i32,
    pub arrays: [*mut c_void; 24],
    pub array_row_caps: [u32; 6],
    pub priv_opp_hand_ptr: *mut i32,
    pub priv_own_prizes_ptr: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineFinishedGame {
    pub slot: u32,
    pub winner: i32,
    pub censored: u8,
    pub _pad: [u8; 3],
    pub decisions: u32,
    pub seed: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineSearchRecord {
    pub status: i32,
    pub terminal: i32,
    pub winner: i32,
    pub select_player: i32,
    pub option_count: i32,
    pub can_submit: i32,
    pub batch_row: i32,
    pub turn: i32,
    pub context: i32,
    pub _pad: i32,
    pub child_id: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelinePoolConfigC {
    pub n_slots: u32,
    pub n_workers: u32,
    pub n_groups: u32,
    pub obs_mode: u8,
    pub action_adapter: u8,
    pub ctde_priv: u8,
    pub tight_seq_len: u8,
    pub mask_flags: u32,
    pub unknown_opponent_rate: f32,
    pub base_seed: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineLegalActionC {
    pub f4_type: i32,
    pub area: i32,
    pub index: i32,
    pub in_play_area: i32,
    pub in_play_index: i32,
    pub attack_id: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineLiveMainHistoryC {
    pub ability_group_used: [u32; 2],
    pub ko_traits: [u32; 2],
    pub ko_attack_traits: [u32; 2],
    /// Each entry must be 0 or 1. Seat indices identify the owner of the KO'd creature.
    pub ko_by_attack: [u8; 2],
    /// Additional public SEAT_FLAG_* state, merged with the base snapshot flags.
    pub additional_seat_flags: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineLiveMainEffectsC {
    /// Active 1-turn Item lock on the acting seat (0 or 1; inactive seat must be 0).
    pub item_lock: [u8; 2],
    /// Active 1-turn retreat lock bound to the acting seat's current Active creature
    /// (0 or 1; inactive seat must be 0; cleared automatically on switch/evolution/turn end).
    pub cant_retreat_active: [u8; 2],
    pub _reserved: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineLiveMainSnapshotC {
    pub turn: i32,
    pub first_player: i32,
    pub supporter_played: u8,
    pub stadium_played: u8,
    pub energy_attached: u8,
    pub retreated: u8,
    pub ko_last_turn: u8,
    pub _pad: [u8; 3],
    pub bad_status: [i32; 2],
    pub poisoned: [u8; 2],
    pub burned: [u8; 2],
    pub n_cards: u32,
    pub card_def_ptr: *const u16,
    pub card_ext_ptr: *const i32,
    pub owner_ptr: *const i32,
    pub area_ptr: *const i32,
    pub parent_slot_ptr: *const i32,
    pub damage_ptr: *const i32,
    pub appear_flag_ptr: *const i32,
    /// Per-root bitmask: bit 0 = activated ability used, bit 1 = promotion trigger used.
    pub ability_used_ptr: *const i32,
    pub seed: u64,
}

pub use prizeline_env::{InferenceBatch as PrizelineInferenceBatch, PolicySpan as PrizelinePolicySpan};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineBatchView {
    pub view: *const PrizelineOutView,
    pub spans: *mut PrizelinePolicySpan,
    pub episodes: *mut u64,
    pub span_count: *mut u32,
    pub ticket: *mut u64,
    pub capacity: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PrizelineRuntimeInfo {
    pub catalog_fingerprint: u64,
    pub schema_fingerprint: u64,
    pub vocab_fingerprint: u64,
    pub abi_version: u32,
    pub simulation_version: u32,
    pub search_version: u32,
    pub n_defs: u32,
    pub n_slots: u32,
    pub n_groups: u32,
    pub n_workers: u32,
    pub action_adapter: u32,
    pub obs_mode: u32,
    pub ctde_priv: u32,
    pub decision_limit: u32,
    pub max_turns: u32,
    pub mask_flags: u32,
    pub unknown_rate_q31: u32,
}
