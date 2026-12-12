use super::*;
use std::mem::{offset_of, size_of};
#[test]
#[cfg(target_pointer_width = "64")]
fn wire_layouts() {
    assert_eq!(size_of::<PrizelinePolicySpan>(), 24);
    assert_eq!(offset_of!(PrizelinePolicySpan, policy), 0);
    assert_eq!(offset_of!(PrizelinePolicySpan, first_row), 8);
    assert_eq!(offset_of!(PrizelinePolicySpan, rows), 12);
    assert_eq!(offset_of!(PrizelinePolicySpan, padded_rows), 16);
    assert_eq!(offset_of!(PrizelinePolicySpan, seq_len), 20);
    assert_eq!(size_of::<PrizelineInferenceBatch>(), 32);
    assert_eq!(offset_of!(PrizelineInferenceBatch, policy), 0);
    assert_eq!(offset_of!(PrizelineInferenceBatch, first_row), 8);
    assert_eq!(offset_of!(PrizelineInferenceBatch, rows), 16);
    assert_eq!(offset_of!(PrizelineInferenceBatch, padded_rows), 24);
    assert_eq!(offset_of!(PrizelineInferenceBatch, seq_len), 28);
    assert_eq!(size_of::<PrizelineBatchView>(), 48);
    assert_eq!(offset_of!(PrizelineBatchView, view), 0);
    assert_eq!(offset_of!(PrizelineBatchView, spans), 8);
    assert_eq!(offset_of!(PrizelineBatchView, episodes), 16);
    assert_eq!(offset_of!(PrizelineBatchView, span_count), 24);
    assert_eq!(offset_of!(PrizelineBatchView, ticket), 32);
    assert_eq!(offset_of!(PrizelineBatchView, capacity), 40);
    assert_eq!(size_of::<PrizelineRuntimeInfo>(), 80);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, catalog_fingerprint), 0);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, schema_fingerprint), 8);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, vocab_fingerprint), 16);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, abi_version), 24);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, simulation_version), 28);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, search_version), 32);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, n_defs), 36);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, n_slots), 40);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, n_groups), 44);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, n_workers), 48);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, action_adapter), 52);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, obs_mode), 56);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, ctde_priv), 60);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, decision_limit), 64);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, max_turns), 68);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, mask_flags), 72);
    assert_eq!(offset_of!(PrizelineRuntimeInfo, unknown_rate_q31), 76);
    assert_eq!(size_of::<PrizelineFieldSlotSpecC>(), 8);
    assert_eq!(offset_of!(PrizelineFieldSlotSpecC, semantic_field), 0);
    assert_eq!(offset_of!(PrizelineFieldSlotSpecC, array_id), 2);
    assert_eq!(offset_of!(PrizelineFieldSlotSpecC, _pad), 3);
    assert_eq!(offset_of!(PrizelineFieldSlotSpecC, col_idx), 4);
    assert_eq!(offset_of!(PrizelineFieldSlotSpecC, valid_col_idx), 6);
    assert_eq!(size_of::<PrizelineStaticZeroGroupC>(), 24);
    assert_eq!(offset_of!(PrizelineStaticZeroGroupC, mask_flag), 0);
    assert_eq!(offset_of!(PrizelineStaticZeroGroupC, array_id), 1);
    assert_eq!(offset_of!(PrizelineStaticZeroGroupC, token_filter), 2);
    assert_eq!(offset_of!(PrizelineStaticZeroGroupC, cols_ptr), 8);
    assert_eq!(offset_of!(PrizelineStaticZeroGroupC, cols_len), 16);
    assert_eq!(size_of::<PrizelineSchemaDescriptorC>(), 304);
    assert_eq!(offset_of!(PrizelineSchemaDescriptorC, zone_codes), 0);
    assert_eq!(offset_of!(PrizelineSchemaDescriptorC, area_codes), 36);
    assert_eq!(offset_of!(PrizelineSchemaDescriptorC, f5_tokens), 84);
    assert_eq!(
        offset_of!(PrizelineSchemaDescriptorC, selection_contexts),
        116
    );
    assert_eq!(offset_of!(PrizelineSchemaDescriptorC, recon_context), 148);
    assert_eq!(
        offset_of!(PrizelineSchemaDescriptorC, text_prompt_types),
        152
    );
    assert_eq!(offset_of!(PrizelineSchemaDescriptorC, f4_types), 160);
    assert_eq!(
        offset_of!(PrizelineSchemaDescriptorC, token_family_order),
        232
    );
    assert_eq!(offset_of!(PrizelineSchemaDescriptorC, f4_eligible_col), 252);
    assert_eq!(
        offset_of!(PrizelineSchemaDescriptorC, recon_directive_ext_id),
        256
    );
    assert_eq!(
        offset_of!(PrizelineSchemaDescriptorC, energy_fetch_attach_ext_id),
        260
    );
    assert_eq!(
        offset_of!(PrizelineSchemaDescriptorC, card_only_reparent_ext_id),
        264
    );
    assert_eq!(offset_of!(PrizelineSchemaDescriptorC, field_slots_ptr), 272);
    assert_eq!(offset_of!(PrizelineSchemaDescriptorC, field_slots_len), 280);
    assert_eq!(
        offset_of!(PrizelineSchemaDescriptorC, static_zero_groups_ptr),
        288
    );
    assert_eq!(
        offset_of!(PrizelineSchemaDescriptorC, static_zero_groups_len),
        296
    );
    assert_eq!(size_of::<PrizelineCardObsMetaC>(), 16);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, supertype), 0);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, stage), 1);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, element), 2);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, base_retreat), 3);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, max_hp), 4);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, prize_value), 6);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, rule_box), 7);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, tera), 8);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, ace_spec), 9);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, energy_provides), 10);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, energy_amount), 12);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, trainer_kind), 13);
    assert_eq!(offset_of!(PrizelineCardObsMetaC, _pad), 14);
    assert_eq!(size_of::<PrizelineVocabMapC>(), 56);
    assert_eq!(offset_of!(PrizelineVocabMapC, card_def_to_ext_ptr), 0);
    assert_eq!(offset_of!(PrizelineVocabMapC, n_defs), 8);
    assert_eq!(offset_of!(PrizelineVocabMapC, attack_by_ext_keys_ptr), 16);
    assert_eq!(offset_of!(PrizelineVocabMapC, attack_by_ext_vals_ptr), 24);
    assert_eq!(offset_of!(PrizelineVocabMapC, n_ext_attacks), 32);
    assert_eq!(offset_of!(PrizelineVocabMapC, card_meta_ptr), 40);
    assert_eq!(offset_of!(PrizelineVocabMapC, n_card_meta), 48);
    assert_eq!(size_of::<PrizelineOutMeta>(), 56);
    assert_eq!(offset_of!(PrizelineOutMeta, active_count), 0);
    assert_eq!(offset_of!(PrizelineOutMeta, seq_len), 4);
    assert_eq!(offset_of!(PrizelineOutMeta, req_cap), 8);
    assert_eq!(offset_of!(PrizelineOutMeta, actual_cap), 32);
    assert_eq!(size_of::<PrizelineOutView>(), 272);
    assert_eq!(offset_of!(PrizelineOutView, meta), 0);
    assert_eq!(offset_of!(PrizelineOutView, records_ptr), 8);
    assert_eq!(offset_of!(PrizelineOutView, active_slots_ptr), 16);
    assert_eq!(offset_of!(PrizelineOutView, acting_seats_ptr), 24);
    assert_eq!(offset_of!(PrizelineOutView, family_count_ptr), 32);
    assert_eq!(offset_of!(PrizelineOutView, arrays), 40);
    assert_eq!(offset_of!(PrizelineOutView, array_row_caps), 232);
    assert_eq!(offset_of!(PrizelineOutView, priv_opp_hand_ptr), 256);
    assert_eq!(offset_of!(PrizelineOutView, priv_own_prizes_ptr), 264);
    assert_eq!(size_of::<PrizelineFinishedGame>(), 24);
    assert_eq!(offset_of!(PrizelineFinishedGame, slot), 0);
    assert_eq!(offset_of!(PrizelineFinishedGame, winner), 4);
    assert_eq!(offset_of!(PrizelineFinishedGame, censored), 8);
    assert_eq!(offset_of!(PrizelineFinishedGame, _pad), 9);
    assert_eq!(offset_of!(PrizelineFinishedGame, decisions), 12);
    assert_eq!(offset_of!(PrizelineFinishedGame, seed), 16);
    assert_eq!(size_of::<PrizelineSearchRecord>(), 48);
    assert_eq!(offset_of!(PrizelineSearchRecord, status), 0);
    assert_eq!(offset_of!(PrizelineSearchRecord, terminal), 4);
    assert_eq!(offset_of!(PrizelineSearchRecord, winner), 8);
    assert_eq!(offset_of!(PrizelineSearchRecord, select_player), 12);
    assert_eq!(offset_of!(PrizelineSearchRecord, option_count), 16);
    assert_eq!(offset_of!(PrizelineSearchRecord, can_submit), 20);
    assert_eq!(offset_of!(PrizelineSearchRecord, batch_row), 24);
    assert_eq!(offset_of!(PrizelineSearchRecord, turn), 28);
    assert_eq!(offset_of!(PrizelineSearchRecord, context), 32);
    assert_eq!(offset_of!(PrizelineSearchRecord, _pad), 36);
    assert_eq!(offset_of!(PrizelineSearchRecord, child_id), 40);
    assert_eq!(size_of::<PrizelinePoolConfigC>(), 32);
    assert_eq!(offset_of!(PrizelinePoolConfigC, n_slots), 0);
    assert_eq!(offset_of!(PrizelinePoolConfigC, n_workers), 4);
    assert_eq!(offset_of!(PrizelinePoolConfigC, n_groups), 8);
    assert_eq!(offset_of!(PrizelinePoolConfigC, obs_mode), 12);
    assert_eq!(offset_of!(PrizelinePoolConfigC, action_adapter), 13);
    assert_eq!(offset_of!(PrizelinePoolConfigC, ctde_priv), 14);
    assert_eq!(offset_of!(PrizelinePoolConfigC, tight_seq_len), 15);
    assert_eq!(offset_of!(PrizelinePoolConfigC, mask_flags), 16);
    assert_eq!(offset_of!(PrizelinePoolConfigC, unknown_opponent_rate), 20);
    assert_eq!(offset_of!(PrizelinePoolConfigC, base_seed), 24);
    assert_eq!(size_of::<PrizelineLegalActionC>(), 24);
    assert_eq!(offset_of!(PrizelineLegalActionC, f4_type), 0);
    assert_eq!(offset_of!(PrizelineLegalActionC, area), 4);
    assert_eq!(offset_of!(PrizelineLegalActionC, index), 8);
    assert_eq!(offset_of!(PrizelineLegalActionC, in_play_area), 12);
    assert_eq!(offset_of!(PrizelineLegalActionC, in_play_index), 16);
    assert_eq!(offset_of!(PrizelineLegalActionC, attack_id), 20);
    assert_eq!(size_of::<PrizelineLiveMainHistoryC>(), 28);
    assert_eq!(offset_of!(PrizelineLiveMainHistoryC, ability_group_used), 0);
    assert_eq!(offset_of!(PrizelineLiveMainHistoryC, ko_traits), 8);
    assert_eq!(offset_of!(PrizelineLiveMainHistoryC, ko_attack_traits), 16);
    assert_eq!(offset_of!(PrizelineLiveMainHistoryC, ko_by_attack), 24);
    assert_eq!(
        offset_of!(PrizelineLiveMainHistoryC, additional_seat_flags),
        26
    );
    assert_eq!(size_of::<PrizelineLiveMainSnapshotC>(), 104);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, turn), 0);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, first_player), 4);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, supporter_played), 8);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, stadium_played), 9);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, energy_attached), 10);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, retreated), 11);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, ko_last_turn), 12);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, _pad), 13);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, bad_status), 16);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, poisoned), 24);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, burned), 26);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, n_cards), 28);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, card_def_ptr), 32);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, card_ext_ptr), 40);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, owner_ptr), 48);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, area_ptr), 56);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, parent_slot_ptr), 64);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, damage_ptr), 72);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, appear_flag_ptr), 80);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, ability_used_ptr), 88);
    assert_eq!(offset_of!(PrizelineLiveMainSnapshotC, seed), 96);
}
