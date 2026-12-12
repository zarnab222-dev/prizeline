/* Compile-time check of include/prizeline.h against the Rust ABI
 * (src/abi.rs, src/layout_tests.rs, and the exported fn signatures).
 * C11:   cc  -std=c11   -Iinclude -fsyntax-only crates/prizeline-ffi/tests/abi_layout.c
 * C++11: c++ -std=c++11 -Iinclude -fsyntax-only -x c++ crates/prizeline-ffi/tests/abi_layout.c */
#include "prizeline.h"

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
template <class A, class B> struct pl_same { enum { value = 0 }; };
template <class A> struct pl_same<A, A> { enum { value = 1 }; };
#define PL_ASSERT(c, m) static_assert(c, m)
#define PL_SIG(fn, T) PL_ASSERT((pl_same<decltype(&fn), T>::value), #fn)
#else
#define PL_ASSERT(c, m) _Static_assert(c, m)
#define PL_SIG(fn, T) PL_ASSERT(_Generic(&(fn), T: 1, default: 0), #fn)
#endif
#define PL_SIZE(T, n) PL_ASSERT(sizeof(T) == (n), "sizeof " #T)
#define PL_OFF(T, f, n) PL_ASSERT(offsetof(T, f) == (n), #T "." #f)

PL_ASSERT(sizeof(float) == 4, "f32");
PL_ASSERT(PRIZELINE_OK == 0, "PRIZELINE_OK");
PL_ASSERT(PRIZELINE_ERR_INVALID_ARG == -1, "PRIZELINE_ERR_INVALID_ARG");
PL_ASSERT(PRIZELINE_ERR_BUFFER_TOO_SMALL == -2, "PRIZELINE_ERR_BUFFER_TOO_SMALL");
PL_ASSERT(PRIZELINE_ERR_BUSY == -3, "PRIZELINE_ERR_BUSY");
PL_ASSERT(PRIZELINE_ERR_INVALID_ACTION == -4, "PRIZELINE_ERR_INVALID_ACTION");
PL_ASSERT(PRIZELINE_ERR_UNSUPPORTED_CARD == -5, "PRIZELINE_ERR_UNSUPPORTED_CARD");
PL_ASSERT(PRIZELINE_ERR_INVARIANT == -6, "PRIZELINE_ERR_INVARIANT");
PL_ASSERT(PRIZELINE_ERR_PANIC == -7, "PRIZELINE_ERR_PANIC");

/* Layouts: 64-bit targets, mirroring layout_tests.rs::wire_layouts. */
#if UINTPTR_MAX == UINT64_MAX
PL_SIZE(PrizelinePolicySpan, 24);
PL_OFF(PrizelinePolicySpan, policy, 0);
PL_OFF(PrizelinePolicySpan, first_row, 8);
PL_OFF(PrizelinePolicySpan, rows, 12);
PL_OFF(PrizelinePolicySpan, padded_rows, 16);
PL_OFF(PrizelinePolicySpan, seq_len, 20);
PL_SIZE(PrizelineInferenceBatch, 32);
PL_OFF(PrizelineInferenceBatch, policy, 0);
PL_OFF(PrizelineInferenceBatch, first_row, 8);
PL_OFF(PrizelineInferenceBatch, rows, 16);
PL_OFF(PrizelineInferenceBatch, padded_rows, 24);
PL_OFF(PrizelineInferenceBatch, seq_len, 28);

PL_SIZE(PrizelineBatchView, 48);
PL_OFF(PrizelineBatchView, view, 0);
PL_OFF(PrizelineBatchView, spans, 8);
PL_OFF(PrizelineBatchView, episodes, 16);
PL_OFF(PrizelineBatchView, span_count, 24);
PL_OFF(PrizelineBatchView, ticket, 32);
PL_OFF(PrizelineBatchView, capacity, 40);

PL_SIZE(PrizelineRuntimeInfo, 80);
PL_OFF(PrizelineRuntimeInfo, catalog_fingerprint, 0);
PL_OFF(PrizelineRuntimeInfo, schema_fingerprint, 8);
PL_OFF(PrizelineRuntimeInfo, vocab_fingerprint, 16);
PL_OFF(PrizelineRuntimeInfo, abi_version, 24);
PL_OFF(PrizelineRuntimeInfo, simulation_version, 28);
PL_OFF(PrizelineRuntimeInfo, search_version, 32);
PL_OFF(PrizelineRuntimeInfo, n_defs, 36);
PL_OFF(PrizelineRuntimeInfo, n_slots, 40);
PL_OFF(PrizelineRuntimeInfo, n_groups, 44);
PL_OFF(PrizelineRuntimeInfo, n_workers, 48);
PL_OFF(PrizelineRuntimeInfo, action_adapter, 52);
PL_OFF(PrizelineRuntimeInfo, obs_mode, 56);
PL_OFF(PrizelineRuntimeInfo, ctde_priv, 60);
PL_OFF(PrizelineRuntimeInfo, decision_limit, 64);
PL_OFF(PrizelineRuntimeInfo, max_turns, 68);
PL_OFF(PrizelineRuntimeInfo, mask_flags, 72);
PL_OFF(PrizelineRuntimeInfo, unknown_rate_q31, 76);

PL_SIZE(PrizelineFieldSlotSpecC, 8);
PL_OFF(PrizelineFieldSlotSpecC, semantic_field, 0);
PL_OFF(PrizelineFieldSlotSpecC, array_id, 2);
PL_OFF(PrizelineFieldSlotSpecC, _pad, 3);
PL_OFF(PrizelineFieldSlotSpecC, col_idx, 4);
PL_OFF(PrizelineFieldSlotSpecC, valid_col_idx, 6);

PL_SIZE(PrizelineStaticZeroGroupC, 24);
PL_OFF(PrizelineStaticZeroGroupC, mask_flag, 0);
PL_OFF(PrizelineStaticZeroGroupC, array_id, 1);
PL_OFF(PrizelineStaticZeroGroupC, token_filter, 2);
PL_OFF(PrizelineStaticZeroGroupC, cols_ptr, 8);
PL_OFF(PrizelineStaticZeroGroupC, cols_len, 16);

PL_SIZE(PrizelineSchemaDescriptorC, 304);
PL_OFF(PrizelineSchemaDescriptorC, zone_codes, 0);
PL_OFF(PrizelineSchemaDescriptorC, area_codes, 36);
PL_OFF(PrizelineSchemaDescriptorC, f5_tokens, 84);
PL_OFF(PrizelineSchemaDescriptorC, selection_contexts, 116);
PL_OFF(PrizelineSchemaDescriptorC, recon_context, 148);
PL_OFF(PrizelineSchemaDescriptorC, text_prompt_types, 152);
PL_OFF(PrizelineSchemaDescriptorC, f4_types, 160);
PL_OFF(PrizelineSchemaDescriptorC, token_family_order, 232);
PL_OFF(PrizelineSchemaDescriptorC, f4_eligible_col, 252);
PL_OFF(PrizelineSchemaDescriptorC, recon_directive_ext_id, 256);
PL_OFF(PrizelineSchemaDescriptorC, energy_fetch_attach_ext_id, 260);
PL_OFF(PrizelineSchemaDescriptorC, card_only_reparent_ext_id, 264);
PL_OFF(PrizelineSchemaDescriptorC, field_slots_ptr, 272);
PL_OFF(PrizelineSchemaDescriptorC, field_slots_len, 280);
PL_OFF(PrizelineSchemaDescriptorC, static_zero_groups_ptr, 288);
PL_OFF(PrizelineSchemaDescriptorC, static_zero_groups_len, 296);

PL_SIZE(PrizelineCardObsMetaC, 16);
PL_OFF(PrizelineCardObsMetaC, supertype, 0);
PL_OFF(PrizelineCardObsMetaC, stage, 1);
PL_OFF(PrizelineCardObsMetaC, element, 2);
PL_OFF(PrizelineCardObsMetaC, base_retreat, 3);
PL_OFF(PrizelineCardObsMetaC, max_hp, 4);
PL_OFF(PrizelineCardObsMetaC, prize_value, 6);
PL_OFF(PrizelineCardObsMetaC, rule_box, 7);
PL_OFF(PrizelineCardObsMetaC, tera, 8);
PL_OFF(PrizelineCardObsMetaC, ace_spec, 9);
PL_OFF(PrizelineCardObsMetaC, energy_provides, 10);
PL_OFF(PrizelineCardObsMetaC, energy_amount, 12);
PL_OFF(PrizelineCardObsMetaC, trainer_kind, 13);
PL_OFF(PrizelineCardObsMetaC, _pad, 14);

PL_SIZE(PrizelineVocabMapC, 56);
PL_OFF(PrizelineVocabMapC, card_def_to_ext_ptr, 0);
PL_OFF(PrizelineVocabMapC, n_defs, 8);
PL_OFF(PrizelineVocabMapC, attack_by_ext_keys_ptr, 16);
PL_OFF(PrizelineVocabMapC, attack_by_ext_vals_ptr, 24);
PL_OFF(PrizelineVocabMapC, n_ext_attacks, 32);
PL_OFF(PrizelineVocabMapC, card_meta_ptr, 40);
PL_OFF(PrizelineVocabMapC, n_card_meta, 48);

PL_SIZE(PrizelineOutMeta, 56);
PL_OFF(PrizelineOutMeta, active_count, 0);
PL_OFF(PrizelineOutMeta, seq_len, 4);
PL_OFF(PrizelineOutMeta, req_cap, 8);
PL_OFF(PrizelineOutMeta, actual_cap, 32);

PL_SIZE(PrizelineOutView, 272);
PL_OFF(PrizelineOutView, meta, 0);
PL_OFF(PrizelineOutView, records_ptr, 8);
PL_OFF(PrizelineOutView, active_slots_ptr, 16);
PL_OFF(PrizelineOutView, acting_seats_ptr, 24);
PL_OFF(PrizelineOutView, family_count_ptr, 32);
PL_OFF(PrizelineOutView, arrays, 40);
PL_OFF(PrizelineOutView, array_row_caps, 232);
PL_OFF(PrizelineOutView, priv_opp_hand_ptr, 256);
PL_OFF(PrizelineOutView, priv_own_prizes_ptr, 264);

PL_SIZE(PrizelineFinishedGame, 24);
PL_OFF(PrizelineFinishedGame, slot, 0);
PL_OFF(PrizelineFinishedGame, winner, 4);
PL_OFF(PrizelineFinishedGame, censored, 8);
PL_OFF(PrizelineFinishedGame, _pad, 9);
PL_OFF(PrizelineFinishedGame, decisions, 12);
PL_OFF(PrizelineFinishedGame, seed, 16);

PL_SIZE(PrizelineSearchRecord, 48);
PL_OFF(PrizelineSearchRecord, status, 0);
PL_OFF(PrizelineSearchRecord, terminal, 4);
PL_OFF(PrizelineSearchRecord, winner, 8);
PL_OFF(PrizelineSearchRecord, select_player, 12);
PL_OFF(PrizelineSearchRecord, option_count, 16);
PL_OFF(PrizelineSearchRecord, can_submit, 20);
PL_OFF(PrizelineSearchRecord, batch_row, 24);
PL_OFF(PrizelineSearchRecord, turn, 28);
PL_OFF(PrizelineSearchRecord, context, 32);
PL_OFF(PrizelineSearchRecord, _pad, 36);
PL_OFF(PrizelineSearchRecord, child_id, 40);

PL_SIZE(PrizelinePoolConfigC, 32);
PL_OFF(PrizelinePoolConfigC, n_slots, 0);
PL_OFF(PrizelinePoolConfigC, n_workers, 4);
PL_OFF(PrizelinePoolConfigC, n_groups, 8);
PL_OFF(PrizelinePoolConfigC, obs_mode, 12);
PL_OFF(PrizelinePoolConfigC, action_adapter, 13);
PL_OFF(PrizelinePoolConfigC, ctde_priv, 14);
PL_OFF(PrizelinePoolConfigC, tight_seq_len, 15);
PL_OFF(PrizelinePoolConfigC, mask_flags, 16);
PL_OFF(PrizelinePoolConfigC, unknown_opponent_rate, 20);
PL_OFF(PrizelinePoolConfigC, base_seed, 24);

PL_SIZE(PrizelineLegalActionC, 24);
PL_OFF(PrizelineLegalActionC, f4_type, 0);
PL_OFF(PrizelineLegalActionC, area, 4);
PL_OFF(PrizelineLegalActionC, index, 8);
PL_OFF(PrizelineLegalActionC, in_play_area, 12);
PL_OFF(PrizelineLegalActionC, in_play_index, 16);
PL_OFF(PrizelineLegalActionC, attack_id, 20);

PL_SIZE(PrizelineLiveMainHistoryC, 28);
PL_OFF(PrizelineLiveMainHistoryC, ability_group_used, 0);
PL_OFF(PrizelineLiveMainHistoryC, ko_traits, 8);
PL_OFF(PrizelineLiveMainHistoryC, ko_attack_traits, 16);
PL_OFF(PrizelineLiveMainHistoryC, ko_by_attack, 24);
PL_OFF(PrizelineLiveMainHistoryC, additional_seat_flags, 26);

PL_SIZE(PrizelineLiveMainSnapshotC, 104);
PL_OFF(PrizelineLiveMainSnapshotC, turn, 0);
PL_OFF(PrizelineLiveMainSnapshotC, first_player, 4);
PL_OFF(PrizelineLiveMainSnapshotC, supporter_played, 8);
PL_OFF(PrizelineLiveMainSnapshotC, stadium_played, 9);
PL_OFF(PrizelineLiveMainSnapshotC, energy_attached, 10);
PL_OFF(PrizelineLiveMainSnapshotC, retreated, 11);
PL_OFF(PrizelineLiveMainSnapshotC, ko_last_turn, 12);
PL_OFF(PrizelineLiveMainSnapshotC, _pad, 13);
PL_OFF(PrizelineLiveMainSnapshotC, bad_status, 16);
PL_OFF(PrizelineLiveMainSnapshotC, poisoned, 24);
PL_OFF(PrizelineLiveMainSnapshotC, burned, 26);
PL_OFF(PrizelineLiveMainSnapshotC, n_cards, 28);
PL_OFF(PrizelineLiveMainSnapshotC, card_def_ptr, 32);
PL_OFF(PrizelineLiveMainSnapshotC, card_ext_ptr, 40);
PL_OFF(PrizelineLiveMainSnapshotC, owner_ptr, 48);
PL_OFF(PrizelineLiveMainSnapshotC, area_ptr, 56);
PL_OFF(PrizelineLiveMainSnapshotC, parent_slot_ptr, 64);
PL_OFF(PrizelineLiveMainSnapshotC, damage_ptr, 72);
PL_OFF(PrizelineLiveMainSnapshotC, appear_flag_ptr, 80);
PL_OFF(PrizelineLiveMainSnapshotC, ability_used_ptr, 88);
PL_OFF(PrizelineLiveMainSnapshotC, seed, 96);
#endif

/* Signatures: exact function pointer types of every exported symbol. */
PL_SIG(prizeline_abi_version, uint32_t (*)(void));
PL_SIG(prizeline_simulation_version, uint32_t (*)(void));
PL_SIG(prizeline_pool_info, int32_t (*)(void *, PrizelineRuntimeInfo *, uint32_t));
PL_SIG(prizeline_search_info, int32_t (*)(void *, PrizelineRuntimeInfo *, uint32_t));
PL_SIG(prizeline_pool_terminal_reason, int32_t (*)(void *, uint32_t, uint32_t *));
PL_SIG(prizeline_search_terminal_reason, int32_t (*)(void *, int64_t, uint32_t *));
PL_SIG(prizeline_pool_create_versioned,
       int32_t (*)(void *, const PrizelinePoolConfigC *, const PrizelineSchemaDescriptorC *,
                   const float *, uint32_t, const PrizelineVocabMapC *, uint32_t, void **));
PL_SIG(prizeline_search_create_versioned,
       int32_t (*)(void *, const PrizelinePoolConfigC *, const PrizelineSchemaDescriptorC *,
                   const float *, uint32_t, const PrizelineVocabMapC *, uint32_t, void **));
PL_SIG(prizeline_pool_step_and_encode_sync,
       int32_t (*)(void *, int32_t, const int32_t *, uint32_t, const uint32_t *, const uint16_t *,
                   const int32_t *, const uint64_t *, uint32_t, PrizelineFinishedGame *, uint32_t,
                   uint32_t *, const PrizelineOutView *));
PL_SIG(prizeline_pool_configure_batches, int32_t (*)(void *, const uint64_t *, uint32_t, uint32_t, uint32_t));
PL_SIG(prizeline_pool_batch_encode, int32_t (*)(void *, int32_t, uint32_t, const PrizelineBatchView *));
PL_SIG(prizeline_pool_batch_submit,
       int32_t (*)(void *, int32_t, uint64_t, const int32_t *, uint32_t, const uint32_t *,
                   const uint16_t *, const int32_t *, const uint64_t *, uint32_t));
PL_SIG(prizeline_pool_batch_wait,
       int32_t (*)(void *, int32_t, uint32_t, const PrizelineBatchView *,
                   PrizelineFinishedGame *, uint32_t, uint32_t *));
PL_SIG(prizeline_pool_batch_release, int32_t (*)(void *, uint64_t));
PL_SIG(prizeline_pool_batch_ready, int32_t (*)(void *, int32_t, uint32_t *));
PL_SIG(prizeline_pool_inference_batches,
       int32_t (*)(void *, uint64_t, uint64_t, PrizelineInferenceBatch *, uint32_t, uint32_t *));
PL_SIG(prizeline_registry_create_standard, int32_t (*)(void **));
PL_SIG(prizeline_registry_destroy, int32_t (*)(void *));
PL_SIG(prizeline_registry_card_count, int32_t (*)(void *, uint32_t *));
PL_SIG(prizeline_registry_resolve_printing,
       int32_t (*)(void *, const uint8_t *, uint32_t, const uint8_t *, uint32_t, uint16_t *));
PL_SIG(prizeline_registry_ability_group_mask, int32_t (*)(void *, uint16_t, uint32_t *));
PL_SIG(prizeline_pool_create,
       int32_t (*)(void *, const PrizelinePoolConfigC *, const PrizelineSchemaDescriptorC *,
                   const PrizelineVocabMapC *, void **));
PL_SIG(prizeline_pool_create_scaled,
       int32_t (*)(void *, const PrizelinePoolConfigC *, const PrizelineSchemaDescriptorC *,
                   const float *, uint32_t, const PrizelineVocabMapC *, void **));
PL_SIG(prizeline_search_create,
       int32_t (*)(void *, const PrizelinePoolConfigC *, const PrizelineSchemaDescriptorC *,
                   const PrizelineVocabMapC *, void **));
PL_SIG(prizeline_search_create_scaled,
       int32_t (*)(void *, const PrizelinePoolConfigC *, const PrizelineSchemaDescriptorC *,
                   const float *, uint32_t, const PrizelineVocabMapC *, void **));
PL_SIG(prizeline_pool_destroy, int32_t (*)(void *));
PL_SIG(prizeline_search_destroy, int32_t (*)(void *));
PL_SIG(prizeline_pool_reset_all,
       int32_t (*)(void *, const uint16_t *, const int32_t *, const uint64_t *, uint32_t));
PL_SIG(prizeline_pool_reset_slot,
       int32_t (*)(void *, uint32_t, const uint16_t *, const int32_t *, uint64_t));
PL_SIG(prizeline_pool_encode_sync, int32_t (*)(void *, int32_t, const PrizelineOutView *));
PL_SIG(prizeline_pool_step_sync,
       int32_t (*)(void *, int32_t, const int32_t *, uint32_t, const uint32_t *, const uint16_t *,
                   const int32_t *, const uint64_t *, uint32_t, PrizelineFinishedGame *, uint32_t,
                   uint32_t *));
PL_SIG(prizeline_pool_step_and_encode_async_submit,
       int32_t (*)(void *, uint32_t, const int32_t *, uint32_t, const uint32_t *, const uint16_t *,
                   const int32_t *, const uint64_t *, uint32_t, PrizelineFinishedGame *, uint32_t,
                   const PrizelineOutView *));
PL_SIG(prizeline_pool_step_and_encode_async_wait, int32_t (*)(void *, uint32_t, uint32_t *));
PL_SIG(prizeline_pool_priv_bags,
       int32_t (*)(void *, const uint32_t *, uint32_t, uint32_t, uint32_t, int32_t *, int32_t *));
PL_SIG(prizeline_pool_snapshot_json,
       int32_t (*)(void *, uint32_t, uint8_t *, uint32_t, uint32_t *));
PL_SIG(prizeline_search_end_context, int32_t (*)(void *, uint32_t));
PL_SIG(prizeline_search_fork_vec_slot, int32_t (*)(void *, void *, uint32_t, uint32_t, int64_t *));
PL_SIG(prizeline_search_get_legal_actions,
       int32_t (*)(void *, int64_t, PrizelineLegalActionC *, uint32_t, uint32_t *));
PL_SIG(prizeline_search_step_many,
       int32_t (*)(void *, const int64_t *, const int32_t *, const uint8_t *, const uint64_t *,
                   uint32_t, PrizelineSearchRecord *, const PrizelineOutView *));
PL_SIG(prizeline_search_begin_live_main,
       int32_t (*)(void *, uint32_t, const PrizelineLiveMainSnapshotC *, int64_t *));
PL_SIG(prizeline_search_begin_live_main_with_history,
       int32_t (*)(void *, uint32_t, const PrizelineLiveMainSnapshotC *,
                   const PrizelineLiveMainHistoryC *, int64_t *));
PL_SIG(prizeline_search_begin_live_main_with_turn_history,
       int32_t (*)(void *, uint32_t, const PrizelineLiveMainSnapshotC *,
                   const PrizelineLiveMainHistoryC *, uint32_t, int64_t *));
PL_SIG(prizeline_search_mark_revealed_hand,
       int32_t (*)(void *, int64_t, int32_t, const uint16_t *, uint32_t, uint32_t *));

int main(void) { return 0; }
