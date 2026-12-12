/* Standalone C11 consumer, linked to the actual shared library.
 * A synthetic all-starter deck exercises transport, not deck legality. */
#include "prizeline.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(c) do { if (!(c)) { fprintf(stderr, "%d: %s\n", __LINE__, #c); exit(1); } } while (0)
#define OK(call) CHECK((call) == PRIZELINE_OK)
enum { N = 5, CARDS = 120, CAP = 128, MULTIPLE = 4 };

typedef struct {
    PrizelineOutMeta meta;
    PrizelineOutView view;
    PrizelineBatchView batch;
    PrizelinePolicySpan spans[N];
    int32_t records[N][14], counts[N][6], hand[N][60], prizes[N][6];
    int64_t slots[N], seats[N];
    uint64_t episodes[N], ticket;
    uint32_t span_count;
} Buffer;

static void init_buffer(Buffer *b) {
    static const size_t bytes[24] = {
        2,16,4,128,32, 32,2,98,116, 4,2,9,8, 4,2,25,2, 4,4,7,6, 8,2,1
    };
    b->view.meta = &b->meta;
    b->view.records_ptr = b->records[0];
    b->view.active_slots_ptr = b->slots;
    b->view.acting_seats_ptr = b->seats;
    b->view.family_count_ptr = b->counts[0];
    b->view.priv_opp_hand_ptr = b->hand[0];
    b->view.priv_own_prizes_ptr = b->prizes[0];
    for (size_t i = 0; i < 6; ++i) b->view.array_row_caps[i] = CAP;
    for (size_t i = 0; i < 24; ++i) {
        b->view.arrays[i] = calloc(N * CAP, bytes[i]);
        CHECK(b->view.arrays[i]);
    }
    b->batch.view = &b->view;
    b->batch.spans = b->spans;
    b->batch.episodes = b->episodes;
    b->batch.span_count = &b->span_count;
    b->batch.ticket = &b->ticket;
    b->batch.capacity = N;
}

static void consume(const Buffer *b, const uint64_t *policy, int32_t *actions, int tick) {
    uint32_t seen = 0;
    CHECK(b->ticket && b->meta.active_count == N && b->span_count >= 2);
    for (uint32_t i = 0; i < b->span_count; ++i) {
        PrizelinePolicySpan p = b->spans[i];
        CHECK(p.first_row == seen && p.rows && p.padded_rows >= p.rows);
        CHECK(p.padded_rows % MULTIPLE == 0 && p.padded_rows <= N + MULTIPLE - 1);
        CHECK(p.seq_len && p.seq_len % 16 == 0 && p.seq_len <= b->meta.seq_len);
        if (i) CHECK(p.policy > b->spans[i-1].policy);
        /* Model a transfer to a fixed shape with inert padding and a validity mask.
         * The host planes contain only real rows, so never read padded_rows here. */
        int8_t device[N + MULTIPLE - 1][CAP * 2] = {{0}};
        uint8_t valid[N + MULTIPLE - 1] = {0};
        CHECK(seen + p.rows <= N);
        memcpy(device, (const int8_t *)b->view.arrays[0] + seen * CAP * 2,
               p.rows * sizeof(device[0]));
        memset(valid, 1, p.rows);
        for (uint32_t j = 0; j < p.padded_rows; ++j) {
            if (!valid[j]) {
                CHECK(j >= p.rows && device[j][0] == 0);
                continue;
            }
            uint32_t row = seen + j;
            int64_t slot = b->slots[row], seat = b->seats[row];
            CHECK(slot >= 0 && slot < N && (seat == 0 || seat == 1));
            CHECK(policy[2*slot + seat] == p.policy && b->episodes[row]);
            CHECK(b->records[slot][7] == (int32_t)row && b->records[slot][9] == tick);
            CHECK(b->records[slot][12] > 0 && b->counts[row][0] > 0);
            actions[row] = (int32_t)(slot % b->records[slot][12]);
        }
        seen += p.rows;
    }
    CHECK(seen == N);
}

/* Legacy consumers submit one action per local slot, even when the two groups
 * have different sizes. A short wait consumes the step, so retry only encode. */
static void check_scaled_v1(void *pool, void *search, Buffer *a, Buffer *b) {
    PrizelineRuntimeInfo actor = {0}, branch = {0};
    OK(prizeline_pool_info(pool, &actor, sizeof(actor)));
    OK(prizeline_search_info(search, &branch, sizeof(branch)));
    CHECK(actor.simulation_version == PRIZELINE_LEGACY && actor.n_groups == 2);
    CHECK(branch.simulation_version == PRIZELINE_LEGACY && branch.search_version == PRIZELINE_LEGACY);
    CHECK(actor.catalog_fingerprint == branch.catalog_fingerprint);
    CHECK(actor.schema_fingerprint == branch.schema_fingerprint);
    CHECK(actor.vocab_fingerprint == branch.vocab_fingerprint);
    CHECK(actor.obs_mode == 1 && branch.obs_mode == 1);

    Buffer *groups[] = {a, b};
    PrizelineFinishedGame done[N];
    const int32_t actions[N] = {0};
    const uint32_t split = N / 2;
    uint32_t count = 0;
    for (uint32_t i = 0; i < 2; ++i) {
        uint32_t offset = i ? split : 0, n = i ? N - split : split;
        PrizelineOutView *view = &groups[i]->view;
        OK(prizeline_pool_encode_sync(pool, (int32_t)i, view));
        if (!i) view->array_row_caps[0] = 1;
        OK(prizeline_pool_step_and_encode_async_submit(pool, i, actions + offset, n,
            NULL, NULL, NULL, NULL, 0, done + offset, n, view));
    }
    OK(prizeline_pool_step_and_encode_async_wait(pool, 1, &count));
    CHECK(count == 0 && b->meta.active_count == N - split);
    CHECK(prizeline_pool_step_and_encode_async_wait(pool, 0, &count) == PRIZELINE_ERR_BUFFER_TOO_SMALL);
    CHECK(count == 0 && a->meta.req_cap[0] > 1);
    a->view.array_row_caps[0] = CAP;
    OK(prizeline_pool_encode_sync(pool, 0, &a->view));
    CHECK(a->meta.active_count == split);
    for (uint32_t slot = 0; slot < N; ++slot) {
        const Buffer *g = groups[slot >= split];
        const int32_t *record = g->records[slot < split ? slot : slot - split];
        int32_t row = record[7];
        CHECK(row >= 0 && (uint32_t)row < g->meta.active_count && g->slots[row] == slot);
        CHECK(record[9] == 1);
        size_t cell = (size_t)row * CAP * 32; /* F5 READOUT, first numeric column */
        CHECK(((const int8_t *)g->view.arrays[4])[cell] == 1);
        CHECK(((const float *)g->view.arrays[3])[cell] == 0.25f);
    }
    int64_t node = 0;
    OK(prizeline_search_fork_vec_slot(search, pool, split, 1, &node));
    OK(prizeline_search_end_context(search, 1));
}

int main(void) {
    void *reg = NULL, *pool = NULL, *search = NULL, *old = NULL, *paired = NULL;
    PrizelinePoolConfigC cfg = {0};
    PrizelineSchemaDescriptorC schema = {0};
    PrizelineVocabMapC vocab = {0};
    PrizelineRuntimeInfo info = {0}, other = {0};
    uint16_t defs[N * CARDS] = {0};
    int32_t ext[N * CARDS], actions[N] = {0};
    const uint64_t seeds[N] = {23, 31, 37, 41, 47};
    const uint64_t policies[N * 2] = {30,10, 20,40, 10,30, 40,20, 30,10};
    Buffer a = {0}, b = {0};
    PrizelineFinishedGame done[N];
    uint32_t count = 0, reason = 255;
    int64_t node = 0;

    CHECK(prizeline_abi_version() == PRIZELINE_ABI_VERSION);
    CHECK(prizeline_simulation_version() == PRIZELINE_V2);
    OK(prizeline_registry_create_standard(&reg));
    OK(prizeline_registry_card_count(reg, &vocab.n_defs));
    int32_t *ids = calloc(vocab.n_defs, sizeof(*ids));
    PrizelineCardObsMetaC *meta = calloc(vocab.n_defs, sizeof(*meta));
    CHECK(ids && meta);
    for (uint32_t i = 0; i < vocab.n_defs; ++i) ids[i] = (int32_t)i + 1;
    vocab.card_def_to_ext_ptr = ids;
    vocab.card_meta_ptr = meta;
    vocab.n_card_meta = vocab.n_defs;
    for (int i = 0; i < N * CARDS; ++i) ext[i] = ids[0];
    for (int i = 0; i < 12; ++i) schema.area_codes[i] = i + 1;
    for (int i = 0; i < 5; ++i) schema.token_family_order[i] = i;
    for (int i = 0; i < 18; ++i) schema.f4_types[i] = i;
    schema.f4_eligible_col = 6;
    cfg.n_slots = N;
    cfg.n_groups = 1;
    cfg.n_workers = 2;
    cfg.ctde_priv = 1;
    cfg.action_adapter = 1;

    CHECK(prizeline_pool_create_versioned(reg, &cfg, &schema, NULL, 0, &vocab, 99, &old) == -1);
    CHECK(!old);
    OK(prizeline_pool_create(reg, &cfg, &schema, &vocab, &old));
    OK(prizeline_pool_create_versioned(reg, &cfg, &schema, NULL, 0, &vocab, PRIZELINE_V2, &pool));
    OK(prizeline_search_create_versioned(reg, &cfg, &schema, NULL, 0, &vocab, PRIZELINE_V2, &search));
    /* One synthetic field: ReadoutDecisionIndex (7) in F5Num (3), with validity. */
    const PrizelineFieldSlotSpecC field = {7, 3, 0, 0, 0};
    const float scale = 0.25f;
    void *legacy_search = NULL;
    schema.field_slots_ptr = &field;
    schema.field_slots_len = 1;
    cfg.n_groups = 2;
    cfg.obs_mode = 1;
    OK(prizeline_pool_create_scaled(reg, &cfg, &schema, &scale, 1, &vocab, &paired));
    OK(prizeline_search_create_scaled(reg, &cfg, &schema, &scale, 1, &vocab, &legacy_search));
    OK(prizeline_registry_destroy(reg));
    free(ids);
    free(meta);
    CHECK(prizeline_pool_info(pool, &info, 1) == -1);
    OK(prizeline_pool_info(pool, &info, sizeof(info)));
    OK(prizeline_search_info(search, &other, sizeof(other)));
    CHECK(info.n_slots == N && info.n_defs == vocab.n_defs && info.ctde_priv == 1);
    CHECK(info.abi_version == PRIZELINE_ABI_VERSION && info.simulation_version == PRIZELINE_V2);
    CHECK(other.search_version == PRIZELINE_V2 && info.catalog_fingerprint);
    CHECK(info.catalog_fingerprint == other.catalog_fingerprint);
    CHECK(info.schema_fingerprint == other.schema_fingerprint && info.vocab_fingerprint == other.vocab_fingerprint);
    OK(prizeline_pool_info(old, &other, sizeof(other)));
    CHECK(other.simulation_version == PRIZELINE_LEGACY);
    init_buffer(&a);
    init_buffer(&b);
    OK(prizeline_pool_reset_all(old, defs, ext, seeds, N));
    CHECK(prizeline_search_fork_vec_slot(search, old, 0, 7, &node) == -1);
    OK(prizeline_pool_encode_sync(old, -1, &a.view));
    OK(prizeline_pool_step_and_encode_sync(old, -1, actions, N, NULL, NULL, NULL, NULL, 0,
                                           done, N, &count, &b.view));
    CHECK(count == 0 && b.records[0][9] == 1);
    OK(prizeline_pool_destroy(old));

    OK(prizeline_pool_reset_all(pool, defs, ext, seeds, N));
    OK(prizeline_pool_configure_batches(pool, policies, N, MULTIPLE, 2));
    OK(prizeline_pool_batch_encode(pool, -1, 0, &a.batch));
    consume(&a, policies, actions, 0);
    CHECK(prizeline_pool_batch_submit(pool, -1, a.ticket + 1, actions, N, NULL, NULL, NULL, NULL, 0) == -1);
    OK(prizeline_pool_batch_submit(pool, -1, a.ticket, actions, N, NULL, NULL, NULL, NULL, 0));
    CHECK(prizeline_pool_batch_wait(pool, -1, 0, &b.batch, done, N, &count) == -3);
    /* Passing a different buffer number cannot alias an outstanding transfer. */
    CHECK(prizeline_pool_batch_wait(pool, -1, 1, &a.batch, done, N, &count) == -1);
    b.batch.capacity = 1;
    CHECK(prizeline_pool_batch_wait(pool, -1, 1, &b.batch, done, N, &count) == -1);
    b.batch.capacity = N;
    b.view.array_row_caps[0] = 0;
    b.ticket = 99;
    b.span_count = 99;
    count = 99;
    CHECK(prizeline_pool_batch_wait(pool, -1, 1, &b.batch, done, N, &count) == -2);
    CHECK(!b.ticket && !b.span_count && b.meta.req_cap[0] && count == 0);
    CHECK(prizeline_pool_batch_submit(pool, -1, a.ticket, actions, N, NULL, NULL, NULL, NULL, 0) == -1);
    b.view.array_row_caps[0] = CAP;
    OK(prizeline_pool_batch_encode(pool, -1, 1, &b.batch));
    consume(&b, policies, actions, 1);
    OK(prizeline_pool_batch_release(pool, a.ticket));
    CHECK(prizeline_pool_batch_release(pool, a.ticket) == -1);
    OK(prizeline_pool_batch_release(pool, b.ticket));
    OK(prizeline_pool_batch_submit(pool, -1, b.ticket, actions, N, NULL, NULL, NULL, NULL, 0));
    OK(prizeline_pool_batch_wait(pool, -1, 0, &a.batch, done, N, &count));
    consume(&a, policies, actions, 2);
    OK(prizeline_pool_terminal_reason(pool, 0, &reason));
    CHECK(reason == PRIZELINE_ONGOING);
    OK(prizeline_search_fork_vec_slot(search, pool, 0, 7, &node));
    OK(prizeline_search_terminal_reason(search, node, &reason));
    CHECK(reason == PRIZELINE_ONGOING);
    OK(prizeline_search_end_context(search, 7));
    OK(prizeline_search_destroy(search));
    OK(prizeline_pool_batch_release(pool, a.ticket));
    OK(prizeline_pool_destroy(pool));
    OK(prizeline_pool_reset_all(paired, defs, ext, seeds, N));
    check_scaled_v1(paired, legacy_search, &a, &b);
    OK(prizeline_search_destroy(legacy_search));
    /* One policy can read two disjoint buffers without waiting for a new cohort. */
    const uint64_t common[N * 2] = {0};
    PrizelineInferenceBatch merged[N];
    uint32_t ready = 0;
    OK(prizeline_pool_reset_all(paired, defs, ext, seeds, N));
    OK(prizeline_pool_configure_batches(paired, common, N, MULTIPLE, 2));
    OK(prizeline_pool_batch_encode(paired, 1, 1, &b.batch));
    OK(prizeline_pool_batch_encode(paired, 0, 0, &a.batch));
    CHECK(prizeline_pool_inference_batches(paired, b.ticket, a.ticket, merged, N, &count) == -1);
    CHECK(prizeline_pool_inference_batches(paired, a.ticket, b.ticket, NULL, 0, &count) == -2);
    CHECK(count == 1);
    OK(prizeline_pool_inference_batches(paired, a.ticket, b.ticket, merged, N, &count));
    CHECK(count == 1 && merged[0].policy == 0 && merged[0].padded_rows == 8);
    CHECK(merged[0].rows[0] == 2 && merged[0].rows[1] == 3);
    CHECK(merged[0].first_row[0] == 0 && merged[0].first_row[1] == 0);
    CHECK(merged[0].seq_len == (a.meta.seq_len > b.meta.seq_len ? a.meta.seq_len : b.meta.seq_len));
    OK(prizeline_pool_batch_release(paired, a.ticket));
    OK(prizeline_pool_batch_release(paired, b.ticket));
    OK(prizeline_pool_batch_submit(paired, 1, b.ticket, actions + 2, 3, NULL, NULL, NULL, NULL, 0));
    OK(prizeline_pool_batch_submit(paired, 0, a.ticket, actions, 2, NULL, NULL, NULL, NULL, 0));
    OK(prizeline_pool_batch_ready(paired, 1, &ready));
    CHECK(ready <= 1);
    OK(prizeline_pool_batch_wait(paired, 0, 0, &a.batch, done, N, &count));
    OK(prizeline_pool_batch_wait(paired, 1, 1, &b.batch, done, N, &count));
    CHECK(a.records[0][9] == 1 && b.records[0][9] == 1);
    OK(prizeline_pool_batch_release(paired, a.ticket));
    OK(prizeline_pool_batch_release(paired, b.ticket));
    OK(prizeline_pool_destroy(paired));
    for (size_t i = 0; i < 24; ++i) {
        free(a.view.arrays[i]);
        free(b.view.arrays[i]);
    }
    puts("prizeline linked C consumer passed");
    return 0;
}
