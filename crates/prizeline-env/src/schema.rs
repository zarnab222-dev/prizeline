//! Runtime-supplied observation schema: zone/area/enum code tables, the
//! semantic-field -> (array, column) slot table, and static-zero mask groups.
//!
//! The external trainer populates `SchemaDescriptor` from its own schema at pool
//! creation; `SchemaDescriptor::reference_v4` is a self-consistent default used by
//! tests and benches. No column position is hard-coded in the packer.

use prizeline_core::PromptKind;

use crate::EnvError;

/// Token families in output order of `family_count` (`F5, F2, F1a, F1b, F4, F3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Family {
    F5 = 0,
    F2 = 1,
    F1a = 2,
    F1b = 3,
    F4 = 4,
    F3 = 5,
}

impl Family {
    pub const COUNT: usize = 6;
    pub const ALL: [Family; 6] = [
        Family::F5,
        Family::F2,
        Family::F1a,
        Family::F1b,
        Family::F4,
        Family::F3,
    ];
}

/// Wire dtype of one output array.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DType {
    I8,
    I16,
    I32,
    /// IEEE-754 binary16 stored as raw `u16` bits.
    F16,
    F32,
}

impl DType {
    pub const fn is_float(self) -> bool {
        matches!(self, DType::F16 | DType::F32)
    }
}

/// The 24 batch data arrays (excluding `family_count` / `seq_len`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum ArrayId {
    F5Header = 0,
    F5Id = 1,
    F5IdValid = 2,
    F5Num = 3,
    F5NumValid = 4,
    F2Int32 = 5,
    F2Int16 = 6,
    F2Int8 = 7,
    F2Float16 = 8,
    F1aInt32 = 9,
    F1aInt16 = 10,
    F1aInt8 = 11,
    F1aFloat16 = 12,
    F1bInt32 = 13,
    F1bInt16 = 14,
    F1bInt8 = 15,
    F1bFloat16 = 16,
    F4Int32 = 17,
    F4Int16 = 18,
    F4Int8 = 19,
    F4Float16 = 20,
    F3Int32 = 21,
    F3Int16 = 22,
    F3Int8 = 23,
}

impl ArrayId {
    pub const COUNT: usize = 24;
    pub const ALL: [ArrayId; 24] = [
        ArrayId::F5Header,
        ArrayId::F5Id,
        ArrayId::F5IdValid,
        ArrayId::F5Num,
        ArrayId::F5NumValid,
        ArrayId::F2Int32,
        ArrayId::F2Int16,
        ArrayId::F2Int8,
        ArrayId::F2Float16,
        ArrayId::F1aInt32,
        ArrayId::F1aInt16,
        ArrayId::F1aInt8,
        ArrayId::F1aFloat16,
        ArrayId::F1bInt32,
        ArrayId::F1bInt16,
        ArrayId::F1bInt8,
        ArrayId::F1bFloat16,
        ArrayId::F4Int32,
        ArrayId::F4Int16,
        ArrayId::F4Int8,
        ArrayId::F4Float16,
        ArrayId::F3Int32,
        ArrayId::F3Int16,
        ArrayId::F3Int8,
    ];

    pub fn from_u8(v: u8) -> Option<Self> {
        Self::ALL.get(v as usize).copied()
    }

    pub const fn family(self) -> Family {
        match self as u8 {
            0..=4 => Family::F5,
            5..=8 => Family::F2,
            9..=12 => Family::F1a,
            13..=16 => Family::F1b,
            17..=20 => Family::F4,
            _ => Family::F3,
        }
    }

    pub const fn dtype(self) -> DType {
        match self {
            ArrayId::F5Header | ArrayId::F5IdValid | ArrayId::F5NumValid => DType::I8,
            ArrayId::F5Id => DType::I32,
            ArrayId::F5Num => DType::F32,
            ArrayId::F2Int32 | ArrayId::F1aInt32 | ArrayId::F1bInt32 | ArrayId::F4Int32 => {
                DType::I32
            }
            ArrayId::F3Int32 => DType::I32,
            ArrayId::F2Int16
            | ArrayId::F1aInt16
            | ArrayId::F1bInt16
            | ArrayId::F4Int16
            | ArrayId::F3Int16 => DType::I16,
            ArrayId::F2Int8
            | ArrayId::F1aInt8
            | ArrayId::F1bInt8
            | ArrayId::F4Int8
            | ArrayId::F3Int8 => DType::I8,
            ArrayId::F2Float16 | ArrayId::F1aFloat16 | ArrayId::F1bFloat16 | ArrayId::F4Float16 => {
                DType::F16
            }
        }
    }

    /// Reference column widths (`DITTO_PROFILE.md` §2.1 batch contract).
    pub const fn reference_width(self) -> u16 {
        match self {
            ArrayId::F5Header => 2,
            ArrayId::F5Id | ArrayId::F5IdValid => 4,
            ArrayId::F5Num | ArrayId::F5NumValid => 32,
            ArrayId::F2Int32 => 8,
            ArrayId::F2Int16 => 1,
            ArrayId::F2Int8 => 98,
            ArrayId::F2Float16 => 58,
            ArrayId::F1aInt32 | ArrayId::F1aInt16 => 1,
            ArrayId::F1aInt8 => 9,
            ArrayId::F1aFloat16 => 4,
            ArrayId::F1bInt32 | ArrayId::F1bInt16 => 1,
            ArrayId::F1bInt8 => 25,
            ArrayId::F1bFloat16 => 1,
            ArrayId::F4Int32 => 1,
            ArrayId::F4Int16 => 2,
            ArrayId::F4Int8 => 7,
            ArrayId::F4Float16 => 3,
            ArrayId::F3Int32 => 2,
            ArrayId::F3Int16 => 1,
            ArrayId::F3Int8 => 1,
        }
    }
}

macro_rules! semantic_fields {
    ($( $name:ident => $arr:ident $(, $valid:ident)? ; )*) => {
        /// Every semantic quantity the packer can emit. The schema maps each to an
        /// `(array, column)`; unmapped fields are simply not written.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u16)]
        pub enum SemanticField { $($name),* }

        impl SemanticField {
            pub const ALL: &'static [SemanticField] = &[$(SemanticField::$name),*];
            pub const COUNT: usize = Self::ALL.len();

            pub fn from_u16(v: u16) -> Option<Self> {
                Self::ALL.get(v as usize).copied()
            }

            /// Array the reference layout places this field in.
            pub const fn reference_array(self) -> ArrayId {
                match self { $(SemanticField::$name => ArrayId::$arr),* }
            }

            /// Validity companion array of the reference layout, if any.
            pub const fn reference_valid_array(self) -> Option<ArrayId> {
                match self { $(SemanticField::$name => semantic_fields!(@valid $($valid)?)),* }
            }
        }
    };
    (@valid) => { None };
    (@valid $v:ident) => { Some(ArrayId::$v) };
}

semantic_fields! {
    // F5 header.
    F5Token => F5Header;
    F5Owner => F5Header;
    // F5 ids.
    StadiumExtId => F5Id, F5IdValid;
    SelectEffectExtId => F5Id, F5IdValid;
    // READOUT.
    ReadoutPhase => F5Num, F5NumValid;
    ReadoutChooserIsSelf => F5Num, F5NumValid;
    ReadoutActiveIsSelf => F5Num, F5NumValid;
    ReadoutDecisionIndex => F5Num, F5NumValid;
    // PRIZE_RACE.
    OwnPrizesLeft => F5Num, F5NumValid;
    OppPrizesLeft => F5Num, F5NumValid;
    // TURN_STATE.
    TurnNumber => F5Num, F5NumValid;
    EnergyAttachedThisTurn => F5Num, F5NumValid;
    SupporterPlayedThisTurn => F5Num, F5NumValid;
    RetreatedThisTurn => F5Num, F5NumValid;
    StadiumPlayedThisTurn => F5Num, F5NumValid;
    KoDuringOppLastTurn => F5Num, F5NumValid;
    // SELECTION.
    SelectType => F5Num, F5NumValid;
    SelectContext => F5Num, F5NumValid;
    SelectMin => F5Num, F5NumValid;
    SelectMax => F5Num, F5NumValid;
    SelectOptionCount => F5Num, F5NumValid;
    RemainDamageCounter => F5Num, F5NumValid;
    // OPPONENT_SUMMARY.
    OppHandCount => F5Num, F5NumValid;
    OppDeckCount => F5Num, F5NumValid;
    OppDiscardCount => F5Num, F5NumValid;
    OppBenchCount => F5Num, F5NumValid;
    // PLAYER_STATE (one token per seat, owner column distinguishes).
    PsHandCount => F5Num, F5NumValid;
    PsDeckCount => F5Num, F5NumValid;
    PsDiscardCount => F5Num, F5NumValid;
    PsLostCount => F5Num, F5NumValid;
    PsPrizesLeft => F5Num, F5NumValid;
    PsBenchCount => F5Num, F5NumValid;
    PsMulliganCount => F5Num, F5NumValid;
    // RESOLUTION.
    PromptSubstage => F5Num, F5NumValid;
    PromptSrcSlot => F5Num, F5NumValid;
    PromptDstSlot => F5Num, F5NumValid;
    // F2 bodies.
    F2CardId => F2Int32;
    F2AttackId0 => F2Int32;
    F2AttackId1 => F2Int32;
    F2ParentRow => F2Int16;
    F2Zone => F2Int8;
    F2Owner => F2Int8;
    F2Multiplicity => F2Int8;
    F2EvidenceBacked => F2Int8;
    F2FaceDown => F2Int8;
    F2IsActive => F2Int8;
    F2CondAsleep => F2Int8;
    F2CondBurned => F2Int8;
    F2CondConfused => F2Int8;
    F2CondParalyzed => F2Int8;
    F2CondPoisoned => F2Int8;
    F2Element => F2Int8;
    F2Stage => F2Int8;
    F2Weakness => F2Int8;
    F2Resistance => F2Int8;
    F2HasRuleBox => F2Int8;
    F2IsTera => F2Int8;
    F2AbilityUsed => F2Int8;
    F2EnteredThisTurn => F2Int8;
    F2HasTool => F2Int8;
    F2EvolutionDepth => F2Int8;
    F2Hp => F2Float16;
    F2MaxHp => F2Float16;
    F2DamageFrac => F2Float16;
    F2Damage => F2Float16;
    F2EnergyTotal => F2Float16;
    F2Energy0 => F2Float16;
    F2Energy1 => F2Float16;
    F2Energy2 => F2Float16;
    F2Energy3 => F2Float16;
    F2Energy4 => F2Float16;
    F2Energy5 => F2Float16;
    F2Energy6 => F2Float16;
    F2Energy7 => F2Float16;
    F2Energy8 => F2Float16;
    F2Energy9 => F2Float16;
    F2RetreatCost => F2Float16;
    F2PrizeValue => F2Float16;
    F2AttachedCount => F2Float16;
    // F1a hidden zones (anonymous counts only).
    F1aCardId => F1aInt32;
    F1aParentRow => F1aInt16;
    F1aZone => F1aInt8;
    F1aOwner => F1aInt8;
    F1aMultiplicity => F1aInt8;
    F1aEvidenceBacked => F1aInt8;
    F1aDeckPosition => F1aInt8;
    F1aSegmentPos => F1aFloat16;
    F1aSegmentSize => F1aFloat16;
    // F1b seen/public non-body cards.
    F1bCardId => F1bInt32;
    F1bParentRow => F1bInt16;
    F1bZone => F1bInt8;
    F1bOwner => F1bInt8;
    F1bMultiplicity => F1bInt8;
    F1bEvidenceBacked => F1bInt8;
    F1bSupertype => F1bInt8;
    F1bTrainerKind => F1bInt8;
    F1bIsAttachedEnergy => F1bInt8;
    F1bIsAttachedTool => F1bInt8;
    F1bIsPreEvolution => F1bInt8;
    F1bIsLost => F1bInt8;
    F1bEnergyProvides0 => F1bInt8;
    F1bEnergyProvides1 => F1bInt8;
    F1bEnergyProvides2 => F1bInt8;
    F1bEnergyProvides3 => F1bInt8;
    F1bEnergyProvides4 => F1bInt8;
    F1bEnergyProvides5 => F1bInt8;
    F1bEnergyProvides6 => F1bInt8;
    F1bEnergyProvides7 => F1bInt8;
    F1bEnergyProvides8 => F1bInt8;
    F1bEnergyProvides9 => F1bInt8;
    F1bIsAceSpec => F1bInt8;
    F1bEnergyUnits => F1bFloat16;
    // F4 action options.
    F4AttackId => F4Int32;
    F4SrcRow => F4Int16;
    F4TgtRow => F4Int16;
    F4Type => F4Int8;
    F4Area => F4Int8;
    F4MaskCount => F4Int8;
    F4MaskNumber => F4Int8;
    F4MaskOrdinal => F4Int8;
    F4Selected => F4Int8;
    F4Eligible => F4Int8;
    F4Count => F4Float16;
    F4Number => F4Float16;
    F4OptionOrdinal => F4Float16;
    // F3 body attacks.
    F3AttackId => F3Int32;
    F3AttackOrdinal => F3Int32;
    F3ParentRow => F3Int16;
    F3CostMet => F3Int8;
    // Appended after the M1b table: a field's position is its wire id, so new
    // fields only ever go here.
    // SELECTION context-card id. Written by the served live mask only.
    SelectContextCard => F5Id, F5IdValid;
    PromptRemainingEnergyUnits => F5Num, F5NumValid;
    PromptRemainingEnergyCards => F5Num, F5NumValid;
    PromptAnnouncedSpecies => F5Num, F5NumValid;
    PromptHitCoin => F5Num, F5NumValid;
    PromptSealedRounds => F5Num, F5NumValid;
    F2AbilityPresent => F2Int8;
    F2ToolCount => F2Float16;
    OwnPrizesTaken => F5Num, F5NumValid;
    OppPrizesTaken => F5Num, F5NumValid;
    OwnBoardPrizeValue => F5Num, F5NumValid;
    OppBoardPrizeValue => F5Num, F5NumValid;
    OwnSinglePrizeFrac => F5Num, F5NumValid;
    OppSinglePrizeFrac => F5Num, F5NumValid;
    TurnFirstPlayer => F5Num, F5NumValid;
    TurnOwnBenchCount => F5Num, F5NumValid;
    TurnOppBenchCount => F5Num, F5NumValid;
    TurnOwnDeckSize => F5Num, F5NumValid;
    TurnOwnHandSize => F5Num, F5NumValid;
    TurnOwnDiscardSize => F5Num, F5NumValid;
    SelectSelectedCount => F5Num, F5NumValid;
    SelectMinRemaining => F5Num, F5NumValid;
    SelectMaxRemaining => F5Num, F5NumValid;
    SelectOrdered => F5Num, F5NumValid;
    SelectLookingCount => F5Num, F5NumValid;
    OppSummaryPrizesLeft => F5Num, F5NumValid;
    OppUnseen => F5Num, F5NumValid;
    OppListKnown => F5Num, F5NumValid;
}

/// `zone` column codes for `f1a/f1b/f2` rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ZoneCodes {
    pub deck: i32,
    pub hand: i32,
    pub discard: i32,
    pub prizes: i32,
    pub stadium: i32,
    pub attached: i32,
    pub looking: i32,
    pub active: i32,
    pub bench: i32,
}

/// `f4_area` codes (distinct numbering from `ZoneCodes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AreaCodes {
    pub deck: i32,
    pub hand: i32,
    pub trash: i32,
    pub active: i32,
    pub bench: i32,
    pub prize: i32,
    pub stadium: i32,
    pub energy: i32,
    pub tool: i32,
    pub pre_evo: i32,
    pub looking: i32,
}

/// `f5_token` codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct F5Tokens {
    pub readout: i32,
    pub prize_race: i32,
    pub turn_state: i32,
    pub selection: i32,
    pub opponent_summary: i32,
    pub player_state: i32,
    pub turn_history: i32,
    pub resolution: i32,
}

/// Selection-context codes used by the live mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SelectionContexts {
    pub setup: (i32, i32),
    pub switch: i32,
    pub promotion: i32,
    pub attach_target: i32,
    pub attach_card: i32,
    pub damage_counter: (i32, i32),
    pub recon_context: i32,
}

/// `f4_type` codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct F4Types {
    pub number: i32,
    pub yes: i32,
    pub no: i32,
    pub card: i32,
    pub tool_card: i32,
    pub energy_card: i32,
    pub energy: i32,
    pub play: i32,
    pub attach: i32,
    pub evolve: i32,
    pub ability: i32,
    pub discard: i32,
    pub retreat: i32,
    pub attack: i32,
    pub end: i32,
    pub skill: i32,
    pub special_condition: i32,
    pub submit: i32,
}

/// External ids that receive special prompt handling in the trainer's mask
/// (named generically; values are opaque caller vocabulary, `-1` = unset).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OverrideExtIds {
    pub recon_directive_ext_id: i32,
    pub energy_fetch_attach_ext_id: i32,
    pub card_only_reparent_ext_id: i32,
}

/// `(select_type, context)` emitted on the SELECTION token for a prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PromptCode {
    pub select_type: i32,
    pub context: i32,
}

/// Number of `PromptKind` discriminants (`0..=19`).
pub const PROMPT_KIND_COUNT: usize = PromptKind::ChooseTrigger as usize + 1;

/// Per-`Element` energy-provision bit columns (bit `e` of `CardObsMeta::energy_provides`).
pub const ENERGY_PROVIDES_FIELDS: [SemanticField; prizeline_core::Element::COUNT] = [
    SemanticField::F1bEnergyProvides0,
    SemanticField::F1bEnergyProvides1,
    SemanticField::F1bEnergyProvides2,
    SemanticField::F1bEnergyProvides3,
    SemanticField::F1bEnergyProvides4,
    SemanticField::F1bEnergyProvides5,
    SemanticField::F1bEnergyProvides6,
    SemanticField::F1bEnergyProvides7,
    SemanticField::F1bEnergyProvides8,
    SemanticField::F1bEnergyProvides9,
];

/// One schema field placement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldSlotSpec {
    pub semantic_field: SemanticField,
    pub array_id: ArrayId,
    pub col_idx: u16,
    /// Companion validity column in the paired valid array (`-1` = none).
    pub valid_col_idx: i16,
    /// Multiplier applied when writing into floating-point arrays (`1.0` = raw).
    pub scale: f32,
}

impl std::hash::Hash for FieldSlotSpec {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let scale = if self.scale == 0.0 { 0 } else { self.scale.to_bits() };
        (self.semantic_field, self.array_id, self.col_idx, self.valid_col_idx, scale).hash(h);
    }
}

/// Static-zero mask-group flags (`StaticZeroGroup::mask_flag` bits).
pub mod mask_flags {
    pub const PUBLIC_FIELDS: u8 = 1 << 0;
    pub const ENERGY_PROVISION: u8 = 1 << 1;
    pub const REMAIN_ENERGY_COST: u8 = 1 << 2;
    pub const EMPTY_TURN_HISTORY: u8 = 1 << 3;
    pub const SNAPSHOT_BELIEF_F1A_SEGMENT: u8 = 1 << 4;
    pub const ALL: u8 = 0x1F;
}

/// Columns zeroed when `mask_flag` is enabled in the live-mask config.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StaticZeroGroup {
    pub mask_flag: u8,
    pub array_id: ArrayId,
    /// F5 token code the group applies to (`-1` = every row of the array).
    pub token_filter: i16,
    pub col_indices: Vec<u16>,
}

/// Complete runtime observation schema.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct SchemaDescriptor {
    pub zone_codes: ZoneCodes,
    pub area_codes: AreaCodes,
    pub f5_tokens: F5Tokens,
    pub selection_contexts: SelectionContexts,
    pub text_prompt_types: [i32; 2],
    pub f4_types: F4Types,
    pub f4_eligible_col: u16,
    pub token_family_order: [Family; 5],
    pub overrides: OverrideExtIds,
    /// SELECTION codes indexed by `PromptKind as usize`.
    pub prompt_codes: [PromptCode; PROMPT_KIND_COUNT],
    /// SELECTION code for the adapter-local retreat bench sub-prompt.
    pub retreat_bench_prompt: PromptCode,
    pub array_widths: [u16; ArrayId::COUNT],
    pub field_slots: Vec<FieldSlotSpec>,
    pub static_zero_groups: Vec<StaticZeroGroup>,
}

impl SchemaDescriptor {
    /// Self-consistent reference layout: every semantic field placed sequentially
    /// in its reference array, reference widths, and the enum codes listed in the
    /// M1 spec. Trainers override this with their runtime schema.
    pub fn reference_v4() -> Self {
        let mut next_col = [0u16; ArrayId::COUNT];
        let mut field_slots = Vec::with_capacity(SemanticField::COUNT);
        for &field in SemanticField::ALL {
            let arr = field.reference_array();
            // Distinct F5 token rows share `F5Num` columns `0..31`.
            let col = match field {
                SemanticField::PromptRemainingEnergyUnits => 0,
                SemanticField::PromptRemainingEnergyCards => 1,
                SemanticField::PromptAnnouncedSpecies => 2,
                SemanticField::PromptHitCoin => 3,
                SemanticField::PromptSealedRounds => 4,
                SemanticField::OwnPrizesTaken => 6,
                SemanticField::OppPrizesTaken => 7,
                SemanticField::OwnBoardPrizeValue => 8,
                SemanticField::OppBoardPrizeValue => 9,
                SemanticField::OwnSinglePrizeFrac => 10,
                SemanticField::OppSinglePrizeFrac => 11,
                SemanticField::TurnFirstPlayer => 12,
                SemanticField::TurnOwnBenchCount => 13,
                SemanticField::TurnOppBenchCount => 14,
                SemanticField::TurnOwnDeckSize => 15,
                SemanticField::TurnOwnHandSize => 16,
                SemanticField::TurnOwnDiscardSize => 17,
                SemanticField::SelectSelectedCount => 18,
                SemanticField::SelectMinRemaining => 19,
                SemanticField::SelectMaxRemaining => 20,
                SemanticField::SelectOrdered => 21,
                SemanticField::SelectLookingCount => 22,
                SemanticField::OppSummaryPrizesLeft => 23,
                SemanticField::OppUnseen => 24,
                SemanticField::OppListKnown => 25,
                _ => {
                    let col = next_col[arr as usize];
                    next_col[arr as usize] += 1;
                    col
                }
            };
            let valid_col_idx = if let Some(valid) = field.reference_valid_array() {
                // Valid arrays mirror their value array column-for-column.
                debug_assert_eq!(valid.family(), arr.family());
                col as i16
            } else {
                -1
            };
            field_slots.push(FieldSlotSpec {
                semantic_field: field,
                array_id: arr,
                col_idx: col,
                valid_col_idx,
                scale: 1.0,
            });
        }
        let f5_tokens = F5Tokens {
            readout: 0,
            prize_race: 1,
            turn_state: 2,
            selection: 3,
            opponent_summary: 4,
            player_state: 5,
            turn_history: 6,
            resolution: 7,
        };
        let selection_contexts = SelectionContexts {
            setup: (1, 2),
            switch: 3,
            promotion: 4,
            attach_target: 21,
            attach_card: 22,
            damage_counter: (14, 16),
            recon_context: 7,
        };
        let mut prompt_codes = [PromptCode::default(); PROMPT_KIND_COUNT];
        let mut set = |k: PromptKind, select_type: i32, context: i32| {
            prompt_codes[k as usize] = PromptCode {
                select_type,
                context,
            };
        };
        set(PromptKind::SetupActive, 1, selection_contexts.setup.0);
        set(PromptKind::SetupBench, 1, selection_contexts.setup.1);
        set(PromptKind::MainAction, 0, 0);
        set(PromptKind::PromoteBenched, 1, selection_contexts.promotion);
        set(PromptKind::ChooseOpponentBenchSwitch, 1, selection_contexts.switch);
        set(PromptKind::ChooseOwnBenchSwitch, 1, selection_contexts.switch);
        set(PromptKind::ChooseDeckSearchCard, 1, 5);
        set(PromptKind::ChooseTopDeckKeep, 1, selection_contexts.recon_context);
        set(PromptKind::ChooseBenchSnipeTarget, 1, 13);
        set(PromptKind::ChooseBenchCounterTarget, 1, selection_contexts.damage_counter.0);
        set(PromptKind::ChooseOpponentEnergyDiscard, 1, 11);
        set(PromptKind::ChooseOpponentEnergyCard, 4, 30);
        set(PromptKind::ChooseRetreatEnergy, 4, 30);
        set(PromptKind::ChooseMulliganDrawCount, 8, 38);
        set(PromptKind::ChoosePrizeSlot, 1, 17);
        set(PromptKind::VmChooseSlot, 1, selection_contexts.attach_target);
        set(PromptKind::VmChooseCardDef, 1, selection_contexts.attach_card);
        set(PromptKind::VmChooseCount, 8, 38);
        set(PromptKind::VmConfirmTrigger, 9, 43);
        set(PromptKind::DiscardExcessBench, 1, selection_contexts.switch);
        set(
            PromptKind::ChooseEndEffect,
            1,
            selection_contexts.attach_card,
        );
        set(PromptKind::ChooseTrigger, 1, selection_contexts.attach_card);

        let col = |f: SemanticField| {
            field_slots
                .iter()
                .find(|s: &&FieldSlotSpec| s.semantic_field == f)
                .map(|s| s.col_idx)
                .expect("reference field placed")
        };
        let cols = |fs: &[SemanticField]| fs.iter().map(|&f| col(f)).collect::<Vec<u16>>();
        use SemanticField as S;
        let turn_unknown = [
            S::EnergyAttachedThisTurn,
            S::SupporterPlayedThisTurn,
            S::RetreatedThisTurn,
            S::StadiumPlayedThisTurn,
        ];
        let player_state = [
            S::PsHandCount,
            S::PsDeckCount,
            S::PsDiscardCount,
            S::PsLostCount,
            S::PsPrizesLeft,
            S::PsBenchCount,
            S::PsMulliganCount,
        ];
        let static_zero_groups = vec![
            StaticZeroGroup {
                mask_flag: mask_flags::PUBLIC_FIELDS,
                array_id: ArrayId::F5Num,
                token_filter: f5_tokens.turn_state as i16,
                col_indices: cols(&turn_unknown),
            },
            StaticZeroGroup {
                mask_flag: mask_flags::PUBLIC_FIELDS,
                array_id: ArrayId::F5NumValid,
                token_filter: f5_tokens.turn_state as i16,
                col_indices: cols(&turn_unknown),
            },
            StaticZeroGroup {
                mask_flag: mask_flags::PUBLIC_FIELDS,
                array_id: ArrayId::F5Num,
                token_filter: f5_tokens.player_state as i16,
                col_indices: cols(&player_state),
            },
            StaticZeroGroup {
                mask_flag: mask_flags::PUBLIC_FIELDS,
                array_id: ArrayId::F5NumValid,
                token_filter: f5_tokens.player_state as i16,
                col_indices: cols(&player_state),
            },
            StaticZeroGroup {
                mask_flag: mask_flags::PUBLIC_FIELDS,
                array_id: ArrayId::F2Int8,
                token_filter: -1,
                col_indices: cols(&[S::F2AbilityUsed]),
            },
            StaticZeroGroup {
                mask_flag: mask_flags::PUBLIC_FIELDS,
                array_id: ArrayId::F3Int8,
                token_filter: -1,
                col_indices: cols(&[S::F3CostMet]),
            },
            StaticZeroGroup {
                mask_flag: mask_flags::ENERGY_PROVISION,
                array_id: ArrayId::F1bInt8,
                token_filter: -1,
                col_indices: cols(&ENERGY_PROVIDES_FIELDS),
            },
            StaticZeroGroup {
                mask_flag: mask_flags::ENERGY_PROVISION,
                array_id: ArrayId::F1bFloat16,
                token_filter: -1,
                col_indices: cols(&[S::F1bEnergyUnits]),
            },
            StaticZeroGroup {
                mask_flag: mask_flags::SNAPSHOT_BELIEF_F1A_SEGMENT,
                array_id: ArrayId::F1aFloat16,
                token_filter: -1,
                col_indices: cols(&[S::F1aSegmentPos, S::F1aSegmentSize]),
            },
            StaticZeroGroup {
                mask_flag: mask_flags::SNAPSHOT_BELIEF_F1A_SEGMENT,
                array_id: ArrayId::F1aInt8,
                token_filter: -1,
                col_indices: cols(&[S::F1aDeckPosition]),
            },
        ];

        Self {
            zone_codes: ZoneCodes {
                deck: 2,
                hand: 1,
                discard: 3,
                prizes: 4,
                stadium: 7,
                attached: 8,
                looking: 9,
                active: 5,
                bench: 6,
            },
            area_codes: AreaCodes {
                deck: 1,
                hand: 2,
                trash: 3,
                active: 4,
                bench: 5,
                prize: 6,
                stadium: 7,
                energy: 8,
                tool: 9,
                pre_evo: 10,
                looking: 12,
            },
            f5_tokens,
            selection_contexts,
            text_prompt_types: [8, 9],
            f4_types: F4Types {
                number: 0,
                yes: 1,
                no: 2,
                card: 3,
                tool_card: 4,
                energy_card: 5,
                energy: 6,
                play: 7,
                attach: 8,
                evolve: 9,
                ability: 10,
                discard: 11,
                retreat: 12,
                attack: 13,
                end: 14,
                skill: 15,
                special_condition: 16,
                submit: 17,
            },
            f4_eligible_col: col(S::F4Eligible),
            token_family_order: [Family::F5, Family::F2, Family::F1a, Family::F1b, Family::F4],
            overrides: OverrideExtIds {
                recon_directive_ext_id: -1,
                energy_fetch_attach_ext_id: -1,
                card_only_reparent_ext_id: -1,
            },
            prompt_codes,
            retreat_bench_prompt: PromptCode {
                select_type: 1,
                context: selection_contexts.switch,
            },
            array_widths: ArrayId::ALL.map(ArrayId::reference_width),
            field_slots,
            static_zero_groups,
        }
    }

    /// Structural validation: columns in range, no duplicate field or column
    /// placement within an array, family order a permutation of the 5 sequence
    /// families, `f4_eligible_col` consistent with the `F4Eligible` slot.
    pub fn validate(&self) -> Result<(), EnvError> {
        let mut fams = self.token_family_order;
        fams.sort();
        if fams != [Family::F5, Family::F2, Family::F1a, Family::F1b, Family::F4] {
            return Err(EnvError::InvalidArg(
                "token_family_order must permute F5, F2, F1a, F1b, F4",
            ));
        }
        let mut seen_field = [false; SemanticField::COUNT];
        let mut used: Vec<Vec<bool>> = self
            .array_widths
            .iter()
            .map(|&w| vec![false; w as usize])
            .collect();
        for slot in &self.field_slots {
            let f = slot.semantic_field as usize;
            if seen_field[f] {
                return Err(EnvError::InvalidArg("semantic field placed twice"));
            }
            seen_field[f] = true;
            if slot.semantic_field.reference_array().family() != slot.array_id.family() {
                return Err(EnvError::InvalidArg("field placed in another family's array"));
            }
            let a = slot.array_id as usize;
            let c = slot.col_idx as usize;
            if c >= used[a].len() {
                return Err(EnvError::InvalidArg("field column out of array width"));
            }
            // F5 fields live on distinct token rows, so columns may be shared there.
            if slot.array_id.family() != Family::F5 && used[a][c] {
                return Err(EnvError::InvalidArg("two fields share one column"));
            }
            used[a][c] = true;
            if !slot.scale.is_finite() || slot.scale <= 0.0 {
                return Err(EnvError::InvalidArg("field scale must be finite and positive"));
            }
            if slot.valid_col_idx >= 0 {
                let Some(valid) = valid_array_of(slot.array_id) else {
                    return Err(EnvError::InvalidArg("valid column on an array without validity"));
                };
                if slot.valid_col_idx as usize >= self.array_widths[valid as usize] as usize {
                    return Err(EnvError::InvalidArg("valid column out of range"));
                }
            }
        }
        if self.f4_eligible_col as usize >= self.array_widths[ArrayId::F4Int8 as usize] as usize {
            return Err(EnvError::InvalidArg("f4_eligible_col out of range"));
        }
        if let Some(e) = self
            .field_slots
            .iter()
            .find(|s| s.semantic_field == SemanticField::F4Eligible)
            && (e.array_id != ArrayId::F4Int8 || e.col_idx != self.f4_eligible_col)
        {
            return Err(EnvError::InvalidArg("f4_eligible_col disagrees with F4Eligible slot"));
        }
        for g in &self.static_zero_groups {
            let w = self.array_widths[g.array_id as usize] as usize;
            if g.col_indices.iter().any(|&c| c as usize >= w) {
                return Err(EnvError::InvalidArg("static-zero column out of range"));
            }
            if g.token_filter >= 0 && g.array_id.family() != Family::F5 {
                return Err(EnvError::InvalidArg("token_filter only applies to F5 arrays"));
            }
        }
        Ok(())
    }
}

/// Companion validity array of a value array (`F5Id -> F5IdValid`, `F5Num -> F5NumValid`).
pub const fn valid_array_of(arr: ArrayId) -> Option<ArrayId> {
    match arr {
        ArrayId::F5Id => Some(ArrayId::F5IdValid),
        ArrayId::F5Num => Some(ArrayId::F5NumValid),
        _ => None,
    }
}

/// `(array, col, (valid_array, valid_col), scale)` placement of one semantic field.
pub(crate) type FieldLoc = (ArrayId, u16, Option<(ArrayId, u16)>, f32);

/// Resolved O(1) field lookup built once per pool.
#[derive(Debug, Clone)]
pub(crate) struct ResolvedSchema {
    pub desc: SchemaDescriptor,
    pub version: crate::SimulationVersion,
    /// `(array, col, valid_array_col, scale)` per `SemanticField`.
    pub lookup: Vec<Option<FieldLoc>>,
}

impl ResolvedSchema {
    pub fn new(desc: SchemaDescriptor, version: crate::SimulationVersion) -> Result<Self, EnvError> {
        desc.validate()?;
        let mut lookup = vec![None; SemanticField::COUNT];
        for s in &desc.field_slots {
            let valid = (s.valid_col_idx >= 0)
                .then(|| valid_array_of(s.array_id).map(|v| (v, s.valid_col_idx as u16)))
                .flatten();
            lookup[s.semantic_field as usize] = Some((s.array_id, s.col_idx, valid, s.scale));
        }
        let card = SemanticField::SelectContextCard as usize;
        if lookup[card].is_none() {
            lookup[card] = inferred_context_card(&desc, &lookup);
        }
        Ok(Self { desc, version, lookup })
    }

    #[inline]
    pub fn width(&self, arr: ArrayId) -> usize {
        self.desc.array_widths[arr as usize] as usize
    }
}

/// Placement of `SelectContextCard` for a descriptor that predates the field.
/// The trainer's SELECTION id row is exactly type, context, context card, and
/// effect, so when the three mapped ids sit in `F5Id` and leave one column
/// free, that column (and its mirrored validity bit) is the context card. Any
/// other shape stays unmapped.
fn inferred_context_card(desc: &SchemaDescriptor, lookup: &[Option<FieldLoc>]) -> Option<FieldLoc> {
    let width = desc.array_widths[ArrayId::F5Id as usize];
    let valid_width = desc.array_widths[ArrayId::F5IdValid as usize];
    let mut free = vec![true; width as usize];
    let mut valid_free = vec![true; valid_width as usize];
    for field in [
        SemanticField::SelectType,
        SemanticField::SelectContext,
        SemanticField::SelectEffectExtId,
    ] {
        match lookup[field as usize] {
            Some((ArrayId::F5Id, col, _, _)) => free[col as usize] = false,
            _ => return None,
        }
    }
    // Never collide with any other mapped F5Id value or F5IdValid validity column.
    for slot in &desc.field_slots {
        if slot.array_id == ArrayId::F5Id {
            free[slot.col_idx as usize] = false;
            if slot.valid_col_idx >= 0 {
                valid_free[slot.valid_col_idx as usize] = false;
            }
        }
    }
    let mut cols = (0..width).filter(|&c| free[c as usize]);
    let (col, None) = (cols.next()?, cols.next()) else {
        return None;
    };
    (col < valid_width && valid_free[col as usize])
        .then_some((ArrayId::F5Id, col, Some((ArrayId::F5IdValid, col)), 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A descriptor without a `SelectContextCard` slot gets the one free id
    /// column of the SELECTION row. An explicit slot, an ambiguous row, or ids
    /// outside `F5Id` are left alone.
    #[test]
    fn context_card_slot_is_inferred_only_from_a_single_free_selection_id_column() {
        use SemanticField as S;
        let loc = |d: SchemaDescriptor| {
            ResolvedSchema::new(d, crate::SimulationVersion::Legacy).expect("valid").lookup[S::SelectContextCard as usize]
        };
        let trainer_ids = |d: &mut SchemaDescriptor, effect_col: u16| {
            d.field_slots.retain(|s| s.semantic_field != S::SelectContextCard);
            for (field, col) in [(S::SelectType, 0), (S::SelectContext, 1), (S::SelectEffectExtId, effect_col)] {
                let slot = d
                    .field_slots
                    .iter_mut()
                    .find(|s| s.semantic_field == field)
                    .expect("placed");
                (slot.array_id, slot.col_idx, slot.valid_col_idx) = (ArrayId::F5Id, col, col as i16);
            }
        };
        let reference = SchemaDescriptor::reference_v4();
        assert_eq!(loc(reference.clone()), Some((ArrayId::F5Id, 2, Some((ArrayId::F5IdValid, 2)), 1.0)));

        let mut d = reference.clone();
        trainer_ids(&mut d, 3);
        assert_eq!(loc(d.clone()), Some((ArrayId::F5Id, 2, Some((ArrayId::F5IdValid, 2)), 1.0)));
        trainer_ids(&mut d, 2);
        assert_eq!(loc(d.clone()), Some((ArrayId::F5Id, 3, Some((ArrayId::F5IdValid, 3)), 1.0)));

        // Two free columns: ambiguous.
        d.array_widths[ArrayId::F5Id as usize] = 5;
        d.array_widths[ArrayId::F5IdValid as usize] = 5;
        assert_eq!(loc(d), None);

        // Reference placement keeps type and context in `F5Num`: nothing to infer.
        let mut d = reference;
        d.field_slots.retain(|s| s.semantic_field != S::SelectContextCard);
        assert_eq!(loc(d), None);
    }

    #[test]
    fn reference_schema_is_valid_and_fits_reference_widths() {
        let s = SchemaDescriptor::reference_v4();
        s.validate().expect("reference schema valid");
        assert_eq!(s.f4_eligible_col, 6, "F4 eligible column is slot 6");
        assert_eq!(s.field_slots.len(), SemanticField::COUNT);
        for arr in ArrayId::ALL {
            assert_eq!(s.array_widths[arr as usize], arr.reference_width());
        }
    }

    #[test]
    fn validation_rejects_out_of_range_and_duplicate_columns() {
        let mut s = SchemaDescriptor::reference_v4();
        s.field_slots[0].col_idx = 99;
        assert!(s.validate().is_err());
        let mut s = SchemaDescriptor::reference_v4();
        let f2 = s
            .field_slots
            .iter()
            .position(|f| f.semantic_field == SemanticField::F2Zone)
            .unwrap();
        let f2b = s
            .field_slots
            .iter()
            .position(|f| f.semantic_field == SemanticField::F2Owner)
            .unwrap();
        s.field_slots[f2b].col_idx = s.field_slots[f2].col_idx;
        assert!(s.validate().is_err());
        let mut s = SchemaDescriptor::reference_v4();
        s.f4_eligible_col = 5;
        assert!(s.validate().is_err());
    }
}
