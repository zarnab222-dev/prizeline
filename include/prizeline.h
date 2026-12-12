/* prizeline C ABI (crates/prizeline-ffi). Checked by crates/prizeline-ffi/tests/abi_layout.c.
 *
 * Except for version queries, functions return PRIZELINE_OK or a negative error. Handles are opaque
 * void * tokens, never dereferenced. Numeric buffers must be initialized, correctly typed and
 * aligned allocations of the extent the call declares; buffers in one call must not overlap
 * an output. Inputs stay readable for the call; outputs stay writable until return (until
 * async_wait or pool destroy for async submissions). Calls on one handle are serialized.
 *
 * PrizelineOutView, for n rows (rows = group size, or n for search_step_many):
 *   records_ptr        int32[n * 14]     active_slots_ptr  int64[n]
 *   acting_seats_ptr   int64[n]          family_count_ptr  int32[n * 6]
 *   priv_opp_hand_ptr  int32[n * 60]     priv_own_prizes_ptr int32[n * 6]
 *     (priv_* are required when the pool has ctde_priv, otherwise optional/NULL)
 *   array_row_caps[family], family order: F5=0 F2=1 F1a=2 F1b=3 F4=4 F3=5
 *   arrays[i] has n * array_row_caps[family] * width elements (f16 = IEEE binary16 bits):
 *     i  name        family dtype width    i  name        family dtype width
 *     0  F5Header    F5     i8    2        12 F1aFloat16  F1a    f16   4
 *     1  F5Id        F5     i32   4        13 F1bInt32    F1b    i32   1
 *     2  F5IdValid   F5     i8    4        14 F1bInt16    F1b    i16   1
 *     3  F5Num       F5     f32   32       15 F1bInt8     F1b    i8    25
 *     4  F5NumValid  F5     i8    32       16 F1bFloat16  F1b    f16   1
 *     5  F2Int32     F2     i32   8        17 F4Int32     F4     i32   1
 *     6  F2Int16     F2     i16   1        18 F4Int16     F4     i16   2
 *     7  F2Int8      F2     i8    98       19 F4Int8      F4     i8    7
 *     8  F2Float16   F2     f16   58       20 F4Float16   F4     f16   3
 *     9  F1aInt32    F1a    i32   1        21 F3Int32     F3     i32   2
 *     10 F1aInt16    F1a    i16   1        22 F3Int16     F3     i16   1
 *     11 F1aInt8     F1a    i8    9        23 F3Int8      F3     i8    1
 */
#ifndef PRIZELINE_H
#define PRIZELINE_H

#include <stdint.h>

#define PRIZELINE_OK 0
#define PRIZELINE_ERR_INVALID_ARG (-1)
#define PRIZELINE_ERR_BUFFER_TOO_SMALL (-2)
#define PRIZELINE_ERR_BUSY (-3)
#define PRIZELINE_ERR_INVALID_ACTION (-4)
#define PRIZELINE_ERR_UNSUPPORTED_CARD (-5)
#define PRIZELINE_ERR_INVARIANT (-6)
#define PRIZELINE_ERR_PANIC (-7)

#define PRIZELINE_ABI_VERSION 2u
#define PRIZELINE_LEGACY 1u
#define PRIZELINE_V2 2u
#define PRIZELINE_SEARCH_LEGACY_EPISODE_CLOCK 0x10001u
#define PRIZELINE_ONGOING 0u
#define PRIZELINE_WIN 1u
#define PRIZELINE_DRAW 2u
#define PRIZELINE_SUDDEN_DEATH_TIEBREAK 3u
#define PRIZELINE_DECISION_LIMIT 4u
#define PRIZELINE_TURN_LIMIT 5u

#ifdef __cplusplus
extern "C" {
#endif

typedef struct PrizelineFieldSlotSpecC {
    uint16_t semantic_field;
    uint8_t array_id;
    uint8_t _pad;
    uint16_t col_idx;
    int16_t valid_col_idx;
} PrizelineFieldSlotSpecC;

typedef struct PrizelineStaticZeroGroupC {
    uint8_t mask_flag;
    uint8_t array_id;
    int16_t token_filter;
    const uint16_t *cols_ptr;
    uint32_t cols_len;
} PrizelineStaticZeroGroupC;

typedef struct PrizelineSchemaDescriptorC {
    int32_t zone_codes[9];
    int32_t area_codes[12];
    int32_t f5_tokens[8];
    int32_t selection_contexts[8];
    int32_t recon_context;
    int32_t text_prompt_types[2];
    int32_t f4_types[18];
    int32_t token_family_order[5];
    int32_t f4_eligible_col;
    int32_t recon_directive_ext_id;
    int32_t energy_fetch_attach_ext_id;
    int32_t card_only_reparent_ext_id;
    const PrizelineFieldSlotSpecC *field_slots_ptr;
    uint32_t field_slots_len;
    const PrizelineStaticZeroGroupC *static_zero_groups_ptr;
    uint32_t static_zero_groups_len;
} PrizelineSchemaDescriptorC;

typedef struct PrizelineCardObsMetaC {
    uint8_t supertype;
    uint8_t stage;
    uint8_t element;
    uint8_t base_retreat;
    uint16_t max_hp;
    uint8_t prize_value;
    uint8_t rule_box;
    uint8_t tera;
    uint8_t ace_spec;
    uint16_t energy_provides;
    uint8_t energy_amount;
    uint8_t trainer_kind;
    uint8_t _pad[2];
} PrizelineCardObsMetaC;

typedef struct PrizelineVocabMapC {
    const int32_t *card_def_to_ext_ptr;
    uint32_t n_defs;
    const int32_t *attack_by_ext_keys_ptr;
    const int32_t *attack_by_ext_vals_ptr;
    uint32_t n_ext_attacks;
    const PrizelineCardObsMetaC *card_meta_ptr;
    uint32_t n_card_meta;
} PrizelineVocabMapC;

typedef struct PrizelineOutMeta {
    uint32_t active_count;
    uint32_t seq_len;
    uint32_t req_cap[6];
    uint32_t actual_cap[6];
} PrizelineOutMeta;

typedef struct PrizelineOutView {
    PrizelineOutMeta *meta;
    int32_t *records_ptr;
    int64_t *active_slots_ptr;
    int64_t *acting_seats_ptr;
    int32_t *family_count_ptr;
    void *arrays[24];
    uint32_t array_row_caps[6];
    int32_t *priv_opp_hand_ptr;
    int32_t *priv_own_prizes_ptr;
} PrizelineOutView;

typedef struct PrizelineFinishedGame {
    uint32_t slot;
    int32_t winner;
    uint8_t censored;
    uint8_t _pad[3];
    uint32_t decisions;
    uint64_t seed;
} PrizelineFinishedGame;

typedef struct PrizelineSearchRecord {
    int32_t status;
    int32_t terminal;
    int32_t winner;
    int32_t select_player;
    int32_t option_count;
    int32_t can_submit;
    int32_t batch_row;
    int32_t turn;
    int32_t context;
    int32_t _pad;
    int64_t child_id;
} PrizelineSearchRecord;

typedef struct PrizelinePoolConfigC {
    uint32_t n_slots;
    uint32_t n_workers;
    uint32_t n_groups;
    uint8_t obs_mode;
    uint8_t action_adapter;
    uint8_t ctde_priv;
    uint8_t tight_seq_len; /* reserved, supply 0 or 1 */
    uint32_t mask_flags;
    float unknown_opponent_rate;
    uint64_t base_seed; /* reserved, seeds come from reset/refill */
} PrizelinePoolConfigC;

typedef struct PrizelineLegalActionC {
    int32_t f4_type;
    int32_t area;
    int32_t index;
    int32_t in_play_area;
    int32_t in_play_index;
    int32_t attack_id;
} PrizelineLegalActionC;

typedef struct PrizelineLiveMainHistoryC {
    uint32_t ability_group_used[2];
    uint32_t ko_traits[2];
    uint32_t ko_attack_traits[2];
    uint8_t ko_by_attack[2];          /* each 0 or 1, indexed by the KO'd creature's owner seat */
    uint8_t additional_seat_flags[2]; /* public SEAT_FLAG_* bits merged into snapshot flags */
} PrizelineLiveMainHistoryC;

typedef struct PrizelineLiveMainSnapshotC {
    int32_t turn;
    int32_t first_player;
    uint8_t supporter_played;
    uint8_t stadium_played;
    uint8_t energy_attached;
    uint8_t retreated;
    uint8_t ko_last_turn;
    uint8_t _pad[3];
    int32_t bad_status[2];
    uint8_t poisoned[2];
    uint8_t burned[2];
    uint32_t n_cards;
    const uint16_t *card_def_ptr;
    const int32_t *card_ext_ptr;
    const int32_t *owner_ptr;
    const int32_t *area_ptr;
    const int32_t *parent_slot_ptr;
    const int32_t *damage_ptr;
    const int32_t *appear_flag_ptr;
    const int32_t *ability_used_ptr; /* per root: bit 0 ability used, bit 1 promotion trigger */
    uint64_t seed;
} PrizelineLiveMainSnapshotC;

typedef struct PrizelinePolicySpan {
    uint64_t policy;
    uint32_t first_row;
    uint32_t rows;
    uint32_t padded_rows;
    uint32_t seq_len;
} PrizelinePolicySpan;

typedef struct PrizelineInferenceBatch {
    uint64_t policy;
    uint32_t first_row[2];
    uint32_t rows[2];
    uint32_t padded_rows;
    uint32_t seq_len;
} PrizelineInferenceBatch;

typedef struct PrizelineBatchView {
    const PrizelineOutView *view;
    PrizelinePolicySpan *spans;
    uint64_t *episodes;
    uint32_t *span_count;
    uint64_t *ticket;
    uint32_t capacity;
} PrizelineBatchView;

typedef struct PrizelineRuntimeInfo {
    uint64_t catalog_fingerprint;
    uint64_t schema_fingerprint;
    uint64_t vocab_fingerprint;
    uint32_t abi_version;
    uint32_t simulation_version;
    uint32_t search_version;
    uint32_t n_defs;
    uint32_t n_slots;
    uint32_t n_groups;
    uint32_t n_workers;
    uint32_t action_adapter;
    uint32_t obs_mode;
    uint32_t ctde_priv;
    uint32_t decision_limit;
    uint32_t max_turns;
    uint32_t mask_flags;
    uint32_t unknown_rate_q31;
} PrizelineRuntimeInfo;

/* Numeric fingerprints compare effective inputs within this build. Archive the
 * binary, schema, map, config and policy digests independently for experiments.
 * The info functions take sizeof(PrizelineRuntimeInfo) as their third argument. */
uint32_t prizeline_abi_version(void);
uint32_t prizeline_simulation_version(void);
int32_t prizeline_pool_info(void *pool, PrizelineRuntimeInfo *info, uint32_t bytes);
int32_t prizeline_search_info(void *search, PrizelineRuntimeInfo *info, uint32_t bytes);
int32_t prizeline_pool_terminal_reason(void *pool, uint32_t slot, uint32_t *reason);
int32_t prizeline_search_terminal_reason(void *search, int64_t node, uint32_t *reason);

/* create and create_scaled always select legacy. The episode-clock intervention
 * pairs with a legacy pool. It preserves legacy rules, features and mask draws.
 * Unknown clocks use decision_index = -1 and an invalid F5 cell. */
int32_t prizeline_pool_create_versioned(
    void *reg, const PrizelinePoolConfigC *cfg, const PrizelineSchemaDescriptorC *schema,
    const float *scales_ptr, uint32_t n_scales, const PrizelineVocabMapC *vocab,
    uint32_t simulation_version, void **out);
int32_t prizeline_search_create_versioned(
    void *reg, const PrizelinePoolConfigC *cfg, const PrizelineSchemaDescriptorC *schema,
    const float *scales_ptr, uint32_t n_scales, const PrizelineVocabMapC *vocab,
    uint32_t search_version, void **out);

/* Signed group ids are -1 for one group or 0/1 for two. Actions are group-local.
 * On -2 the step and finished rows committed. Grow and call encode_sync only. */
int32_t prizeline_pool_step_and_encode_sync(
    void *pool, int32_t id, const int32_t *actions, uint32_t n, const uint32_t *slots,
    const uint16_t *defs, const int32_t *ext, const uint64_t *seeds, uint32_t refills,
    PrizelineFinishedGame *finished, uint32_t cap, uint32_t *count, const PrizelineOutView *view);

/* Ticketed calls replace ordinary encode/step on a configured pool.
 * policies is uint64_t[n_slots][2], frozen by global slot and seat. Set it
 * before the first batch. To replace it, reset_all and release every lease.
 * Buffer ids in [0, buffers) are independent of lane groups. Use one owner.
 * Batch capacity covers both spans and episodes, at least the group's slots.
 * Each span covers real contiguous rows [first_row, first_row+rows). If using
 * padded_rows on device, initialize and mask extra rows. Transfer real rows only.
 * For row i, slot = active_slots_ptr[i], seat = acting_seats_ptr[i]. Pair slot
 * with episodes[i] to identify a trajectory. records_ptr uses group-local slots.
 * Submit only real actions in packed order. Refill slots are global. Inputs
 * are copied by submit. Each ticket can step once and release once in either
 * order. Keep every view output, spans and episodes live and disjoint until
 * release. Only release after all readers, including DMA, have completed.
 * A busy buffer or invalid layout leaves a wait pending. On -2 wait has
 * committed actions and finished rows. Both -2 and worker panic clear ticket
 * and span_count. On -2 grow and retry batch_encode only.
 * A worker failure (-7) invalidates the group until every slot is reset.
 * A reset invalidates actions. It never signals transfer completion. */
int32_t prizeline_pool_configure_batches(void *pool, const uint64_t *policies, uint32_t n_slots,
                                         uint32_t row_multiple, uint32_t buffers);
int32_t prizeline_pool_batch_encode(void *pool, int32_t id, uint32_t buffer, const PrizelineBatchView *batch);
int32_t prizeline_pool_batch_submit(
    void *pool, int32_t id, uint64_t ticket, const int32_t *actions, uint32_t n_active,
    const uint32_t *slots, const uint16_t *defs, const int32_t *ext,
    const uint64_t *seeds, uint32_t refills);
int32_t prizeline_pool_batch_wait(void *pool, int32_t id, uint32_t buffer,
                                  const PrizelineBatchView *batch, PrizelineFinishedGame *finished,
                                  uint32_t cap, uint32_t *count);
int32_t prizeline_pool_batch_release(void *pool, uint64_t ticket);

/* Nonblocking hint for a submitted group. 1 means that wait can collect all
 * workers, including failures. Only wait commits outcomes and writes rows. */
int32_t prizeline_pool_batch_ready(void *pool, int32_t id, uint32_t *ready);

/* Pass the lane 0 and 1 tickets, or (ticket,0) for a single-group pool.
 * Zero skips a lane. Each included batch must still be actionable and leased.
 * For each policy, copy rows[i] starting at first_row[i] from each source
 * in lane order into one device batch. Pad only after the last real row.
 * Return actions to the original lane ranges. A short plan returns -2 and
 * the required count, with no commit or release. At most n_slots entries. */
int32_t prizeline_pool_inference_batches(void *pool, uint64_t first, uint64_t second,
                                        PrizelineInferenceBatch *out, uint32_t cap, uint32_t *count);

/* Registry. */
int32_t prizeline_registry_create_standard(void **out);
int32_t prizeline_registry_destroy(void *reg);
int32_t prizeline_registry_card_count(void *reg, uint32_t *out);
int32_t prizeline_registry_resolve_printing(void *reg, const uint8_t *set, uint32_t n_set,
                                            const uint8_t *number, uint32_t n_number,
                                            uint16_t *out);
int32_t prizeline_registry_ability_group_mask(void *reg, uint16_t def_id, uint32_t *out_mask);

/* Vectorized pool. */
int32_t prizeline_pool_create(void *reg, const PrizelinePoolConfigC *cfg,
                              const PrizelineSchemaDescriptorC *schema,
                              const PrizelineVocabMapC *vocab, void **out);
int32_t prizeline_pool_create_scaled(void *reg, const PrizelinePoolConfigC *cfg,
                                     const PrizelineSchemaDescriptorC *schema,
                                     const float *scales_ptr, uint32_t n_scales,
                                     const PrizelineVocabMapC *vocab, void **out);
int32_t prizeline_pool_destroy(void *pool);
int32_t prizeline_pool_reset_all(void *pool, const uint16_t *defs, const int32_t *ext,
                                 const uint64_t *seeds, uint32_t n);
int32_t prizeline_pool_reset_slot(void *pool, uint32_t slot, const uint16_t *defs,
                                  const int32_t *ext, uint64_t seed);
int32_t prizeline_pool_encode_sync(void *pool, int32_t id, const PrizelineOutView *view);
int32_t prizeline_pool_step_sync(void *pool, int32_t id, const int32_t *actions, uint32_t n,
                                 const uint32_t *slots, const uint16_t *defs, const int32_t *ext,
                                 const uint64_t *seeds, uint32_t refills,
                                 PrizelineFinishedGame *finished, uint32_t cap, uint32_t *count);
int32_t prizeline_pool_step_and_encode_async_submit(
    void *pool, uint32_t id, const int32_t *actions, uint32_t n, const uint32_t *slots,
    const uint16_t *defs, const int32_t *ext, const uint64_t *seeds, uint32_t refills,
    PrizelineFinishedGame *finished, uint32_t cap, const PrizelineOutView *view);
int32_t prizeline_pool_step_and_encode_async_wait(void *pool, uint32_t id, uint32_t *count);
int32_t prizeline_pool_priv_bags(void *pool, const uint32_t *slots, uint32_t n, uint32_t max_hand,
                                 uint32_t max_prizes, int32_t *hand, int32_t *prizes);
int32_t prizeline_pool_snapshot_json(void *pool, uint32_t slot, uint8_t *out_buf, uint32_t buf_cap,
                                     uint32_t *out_len);

/* Search pool. */
int32_t prizeline_search_create(void *reg, const PrizelinePoolConfigC *cfg,
                                const PrizelineSchemaDescriptorC *schema,
                                const PrizelineVocabMapC *vocab, void **out);
int32_t prizeline_search_create_scaled(void *reg, const PrizelinePoolConfigC *cfg,
                                       const PrizelineSchemaDescriptorC *schema,
                                       const float *scales_ptr, uint32_t n_scales,
                                       const PrizelineVocabMapC *vocab, void **out);
int32_t prizeline_search_destroy(void *search);
int32_t prizeline_search_end_context(void *search, uint32_t ctx);
int32_t prizeline_search_fork_vec_slot(void *search, void *pool, uint32_t slot, uint32_t ctx,
                                       int64_t *out);
int32_t prizeline_search_get_legal_actions(void *search, int64_t node,
                                           PrizelineLegalActionC *actions, uint32_t cap,
                                           uint32_t *count);
int32_t prizeline_search_step_many(void *search, const int64_t *nodes, const int32_t *actions,
                                   const uint8_t *honest, const uint64_t *nonces, uint32_t n,
                                   PrizelineSearchRecord *records, const PrizelineOutView *view);
int32_t prizeline_search_begin_live_main(void *search, uint32_t ctx,
                                         const PrizelineLiveMainSnapshotC *snap, int64_t *out);
int32_t prizeline_search_begin_live_main_with_history(void *search, uint32_t ctx,
                                                      const PrizelineLiveMainSnapshotC *snap,
                                                      const PrizelineLiveMainHistoryC *history,
                                                      int64_t *out);
int32_t prizeline_search_begin_live_main_with_turn_history(
    void *search, uint32_t ctx, const PrizelineLiveMainSnapshotC *snap,
    const PrizelineLiveMainHistoryC *history, uint32_t played_supporter_traits, int64_t *out);
int32_t prizeline_search_mark_revealed_hand(void *search, int64_t node, int32_t seat_raw,
                                            const uint16_t *card_defs, uint32_t n_cards,
                                            uint32_t *out_marked);

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* PRIZELINE_H */
