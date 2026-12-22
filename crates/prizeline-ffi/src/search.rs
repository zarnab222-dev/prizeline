use super::*;
use prizeline_core::{
    CardDefId, MAX_BOARD_SLOTS, Seat, SettledBoardSlot, SettledMainSnapshot, active_slot, state::*,
};

/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_end_context(search: *mut c_void, ctx: u32) -> i32 {
    unsafe {
        boundary(|_g| {
            SEARCH.with(search, |s| {
                s.env.end_context(ctx);
                s.live_hands.retain(|_, (c, _)| *c != ctx);
                Ok(())
            })
        })
    }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_fork_vec_slot(
    search: *mut c_void,
    pool: *mut c_void,
    slot: u32,
    ctx: u32,
    out: *mut i64,
) -> i32 {
    unsafe {
        boundary(|g| {
            SEARCH.with(search, |s| {
                POOLS.with(pool, |p| {
                    p.reserve(g)?;
                    let out = g.output(out, 1)?;
                    out.set(s.env.fork_from_slot(&p.env, slot as usize, ctx)?)
                })
            })
        })
    }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_get_legal_actions(
    search: *mut c_void,
    node: i64,
    actions: *mut PrizelineLegalActionC,
    cap: u32,
    count: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            SEARCH.with(search, |s| {
                let out = g.output(actions, cap as usize)?;
                let len = g.output(count, 1)?;
                let opts = s.env.legal_options(node)?;
                len.set(opts.len() as u32)?;
                if opts.len() > cap as usize {
                    return Err(Error::BufferTooSmall { req_cap: [0; 6] });
                }
                let hand = s.live_hands.get(&node);
                let options: Vec<_> = opts
                    .iter()
                    .map(|a| {
                        let index = if a.area == s.schema.area_codes.hand {
                            hand.and_then(|(_, h)| h.get(a.index as usize))
                                .copied()
                                .unwrap_or(a.index)
                        } else {
                            a.index
                        };
                        PrizelineLegalActionC {
                            f4_type: a.kind,
                            area: a.area,
                            index,
                            in_play_area: a.in_play_area,
                            in_play_index: a.in_play_index,
                            attack_id: a.attack_id,
                        }
                    })
                    .collect();
                out.write(&options)
            })
        })
    }
}
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_step_many(
    search: *mut c_void,
    nodes: *const i64,
    actions: *const i32,
    honest: *const u8,
    nonces: *const u64,
    n: u32,
    records: *mut PrizelineSearchRecord,
    view: *const PrizelineOutView,
) -> i32 {
    unsafe {
        boundary(|g| {
            SEARCH.with(search, |s| {
                let n = n as usize;
                let ids = g.read(nodes, n)?;
                let actions = g.read(actions, n)?;
                let flags = g
                    .read(honest, n)?
                    .iter()
                    .copied()
                    .map(config::flag)
                    .collect::<Result<Vec<_>>>()?;
                let nonces = g.read(nonces, n)?;
                let out = g.output(records, n)?;
                let result = View::check(g, view, n, false)?
                    .encode(|out| s.env.step_many(ids, actions, &flags, nonces, Some(out)))?;
                let records: Vec<_> = result
                    .into_iter()
                    .map(|r| PrizelineSearchRecord {
                        status: r.status,
                        terminal: r.terminal,
                        winner: r.winner,
                        select_player: r.select_player,
                        option_count: r.option_count,
                        can_submit: r.can_submit,
                        batch_row: r.batch_row,
                        turn: r.turn,
                        context: r.context,
                        _pad: 0,
                        child_id: r.child_id,
                    })
                    .collect();
                out.write(&records)
            })
        })
    }
}

type Card = (CardDefId, i32);
#[derive(Default)]
struct Body {
    root: Option<Card>,
    under: Vec<Card>,
    energy: Vec<Card>,
    tools: Vec<Card>,
    damage: u16,
    entered: u16,
    used: u8,
    moved_to_active_this_turn: bool,
    cant_evolve_this_turn: bool,
}
#[derive(Default)]
struct Piles {
    defs: Vec<u16>,
    hand: Vec<Card>,
    discard: Vec<Card>,
    deck: Vec<Card>,
    prizes: Vec<Card>,
    benched: usize,
}

fn seat(v: i32) -> Result<Seat> {
    match v {
        0 => Ok(Seat::P0),
        1 => Ok(Seat::P1),
        _ => Err(invalid("invalid seat")),
    }
}

fn live_main(
    g: &mut Guard<'_>,
    s: &mut Search,
    ctx: u32,
    snap: PrizelineLiveMainSnapshotC,
    extra: PrizelineLiveMainHistoryC,
    played_supporter_traits: u32,
    effects_c: PrizelineLiveMainEffectsC,
) -> Result<i64> {
    let history = SettledMainHistory {
        played_supporter_traits,
        ko_traits: extra.ko_traits,
        ko_attack_traits: extra.ko_attack_traits,
        ko_by_attack: [
            config::flag(extra.ko_by_attack[0])?,
            config::flag(extra.ko_by_attack[1])?,
        ],
    };
    let n = snap.n_cards as usize;
    let per = s.env.catalog().format().deck_size_per_seat as usize;
    if n != 2 * per {
        return Err(invalid("snapshot card count"));
    }
    let turn = u16::try_from(snap.turn)
        .ok()
        .filter(|&t| t > 0)
        .ok_or(invalid("turn out of range"))?;
    let first = seat(snap.first_player)?;
    let active = if turn % 2 == 1 {
        first
    } else {
        first.opponent()
    };
    let defs = g.read(snap.card_def_ptr, n)?;
    let exts = g.read(snap.card_ext_ptr, n)?;
    let owners = g.read(snap.owner_ptr, n)?;
    let areas = g.read(snap.area_ptr, n)?;
    let parents = g.read(snap.parent_slot_ptr, n)?;
    let damages = g.read(snap.damage_ptr, n)?;
    let appear = g.read(snap.appear_flag_ptr, n)?;
    let used = g.read(snap.ability_used_ptr, n)?;
    let a = s.schema.area_codes;
    let mut bodies: [Body; MAX_BOARD_SLOTS] = Default::default();
    let mut piles: [Piles; 2] = Default::default();
    let mut stadium = None;
    let mut stadium_partner = None;
    for i in 0..n {
        let owner = seat(owners[i])?;
        let pile = &mut piles[owner as usize];
        pile.defs.push(defs[i]);
        let card = (CardDefId(defs[i]), exts[i]);
        let area = areas[i];
        if [a.energy, a.tool, a.pre_evo].contains(&area) {
            let local = usize::try_from(parents[i])
                .ok()
                .filter(|&x| x < MAX_BOARD_SLOTS / 2)
                .ok_or(invalid("invalid attachment slot"))?;
            let b = &mut bodies[active_slot(owner) + local];
            if area == a.energy {
                b.energy.push(card)
            } else if area == a.tool {
                b.tools.push(card)
            } else {
                b.under.push(card)
            }
            continue;
        }
        if parents[i] != -1 {
            return Err(invalid("unexpected parent slot"));
        }
        if area == a.active || area == a.bench {
            let mut slot = active_slot(owner);
            if area == a.bench {
                pile.benched += 1;
                if pile.benched >= MAX_BOARD_SLOTS / 2 {
                    return Err(invalid("too many bench roots"));
                }
                slot += pile.benched;
            }
            let b = &mut bodies[slot];
            if b.root.replace(card).is_some() {
                return Err(invalid("duplicate root"));
            }
            b.damage = damages[i]
                .try_into()
                .map_err(|_| invalid("invalid damage"))?;
            if !(0..=7).contains(&appear[i]) {
                return Err(invalid("invalid appear flag"));
            }
            b.entered = if (appear[i] & 1) != 0 { turn } else { turn - 1 };
            b.moved_to_active_this_turn = (appear[i] & 4) != 0;
            b.cant_evolve_this_turn = (appear[i] & 2) != 0;
            b.used = u8::try_from(used[i])
                .ok()
                .filter(|mask| mask & !ABILITY_USED_MASK == 0)
                .ok_or(invalid("unsupported per-copy usage bits"))?;
        } else if area == a.hand {
            pile.hand.push(card)
        } else if area == a.trash {
            pile.discard.push(card)
        } else if area == a.deck {
            pile.deck.push(card)
        } else if area == a.prize {
            pile.prizes.push(card)
        } else if area == a.stadium {
            if let Some((first_def, _, first_owner)) = stadium {
                if first_owner != owner || stadium_partner.is_some() {
                    return Err(invalid("duplicate stadium"));
                }
                if card.0 < first_def {
                    let prev = stadium.replace((card.0, card.1, owner)).expect("stadium");
                    stadium_partner = Some((prev.0, prev.1));
                } else {
                    stadium_partner = Some((card.0, card.1));
                }
            } else {
                stadium = Some((card.0, card.1, owner));
            }
        } else {
            return Err(invalid("unknown snapshot area"));
        }
    }
    if piles.iter().any(|p| p.defs.len() != per) {
        return Err(invalid("owner card count"));
    }
    let mut board = std::array::from_fn(|i| {
        let b = &bodies[i];
        SettledBoardSlot {
            root: b.root,
            under_evolutions: &b.under,
            attached_energy: &b.energy,
            attached_tools: &b.tools,
            damage: b.damage,
            special_conditions: 0,
            turn_entered: b.entered,
            ability_used_mask: b.used,
            moved_to_active_this_turn: b.moved_to_active_this_turn,
            cant_evolve_this_turn: b.cant_evolve_this_turn,
            evolved_this_turn: !b.under.is_empty()
                && i32::from(b.entered) == snap.turn
                && !b.cant_evolve_this_turn,
        }
    });
    for seat in [Seat::P0, Seat::P1] {
        let i = seat as usize;
        let bad = match snap.bad_status[i] {
            0 => 0,
            1 => COND_ASLEEP,
            2 => COND_PARALYZED,
            3 => COND_CONFUSED,
            _ => return Err(invalid("unknown condition")),
        };
        board[active_slot(seat)].special_conditions = bad
            | if snap.burned[i] != 0 { COND_BURNED } else { 0 }
            | if snap.poisoned[i] != 0 {
                COND_POISONED
            } else {
                0
            };
    }
    let mut flags = extra.additional_seat_flags;
    for (b, mask) in [
        (snap.energy_attached, SEAT_FLAG_ENERGY_ATTACHED),
        (snap.supporter_played, SEAT_FLAG_SUPPORTER_PLAYED),
        (snap.stadium_played, SEAT_FLAG_STADIUM_PLAYED),
        (snap.retreated, SEAT_FLAG_RETREATED),
        (snap.ko_last_turn, SEAT_FLAG_KO_DURING_OPP_LAST_TURN),
    ] {
        if config::flag(b)? {
            flags[active as usize] |= mask
        } else if flags[active as usize] & mask != 0 {
            return Err(invalid("additional flag contradicts the base snapshot"));
        }
    }
    let mut bench_limit = [s.env.catalog().format().bench_limit; 2];
    if let Some((stad_def, _, _)) = stadium
        && let Some(def) = s.env.catalog().card_defs().get(usize::from(stad_def.0))
        && let prizeline_core::spec::PassiveEffect::ExpandedBenchIfTeraInPlay { limit } =
            def.passive
    {
        for (seat_idx, seat_limit) in bench_limit.iter_mut().enumerate() {
            let base = seat_idx * 9;
            let has_tera = board[base..base + 9].iter().any(|slot| {
                slot.root.is_some_and(|(d, _)| {
                    s.env.catalog().card_defs()
                        .get(usize::from(d.0))
                        .is_some_and(|cd| cd.is_tera)
                })
            });
            if has_tera {
                *seat_limit = (*seat_limit).max(limit.min(8));
            }
        }
    }
    let second_attack_only = config::flag(snap._pad[0])?;
    if snap._pad[1] != 0 || snap._pad[2] != 0 {
        return Err(invalid("nonzero reserved padding"));
    }
    // Note: the v1 104-byte C ABI `PrizelineLiveMainSnapshotC` encodes turn flags,
    // `second_attack_only` (`_pad[0]`), and per-slot `cant_evolve_this_turn` (`appear_flag & 2`),
    // and intentionally does not carry arbitrary lasting `SettledEffect`s (callers with active
    // lasting effects should fork via `prizeline_search_fork_vec_slot` or Rust `from_settled_main_snapshot`).
    if effects_c._reserved != [0; 4] {
        return Err(invalid("nonzero reserved effects padding"));
    }
    let mut settled_effects = Vec::with_capacity(2);
    for (seat_idx, owner) in [Seat::P0, Seat::P1].into_iter().enumerate() {
        let item_l = config::flag(effects_c.item_lock[seat_idx])?;
        let ret_l = config::flag(effects_c.cant_retreat_active[seat_idx])?;
        if (item_l || ret_l) && owner != active {
            return Err(invalid("1-turn live lock outside active seat"));
        }
        if item_l {
            settled_effects.push(SettledEffect {
                kind: EffectKind::ItemLock,
                subject_seat: owner,
                subject_slot: None,
                expiry_turn: turn.saturating_add(1),
                expiry_phase: Phase::TurnStartDraw,
                param: 0,
                extra: 0,
                flags: 0,
                source_slot: None,
            });
        }
        if ret_l {
            settled_effects.push(SettledEffect {
                kind: EffectKind::CantRetreat,
                subject_seat: owner,
                subject_slot: Some(active_slot(owner) as u8),
                expiry_turn: turn.saturating_add(1),
                expiry_phase: Phase::TurnStartDraw,
                param: 0,
                extra: 0,
                flags: 0,
                source_slot: None,
            });
        }
    }
    let snapshot = SettledMainSnapshot {
        run_seed: snap.seed,
        episode_id: 0,
        turn,
        first_seat: first,
        active_seat: active,
        flags,
        bench_limit,
        ability_group_used: extra.ability_group_used,
        effects: &settled_effects,
        stadium,
        stadium_partner,
        second_attack_only,
        board_slots: &board,
        deck: piles.each_ref().map(|p| p.deck.as_slice()),
        hand: piles.each_ref().map(|p| p.hand.as_slice()),
        discard: piles.each_ref().map(|p| p.discard.as_slice()),
        prizes: piles.each_ref().map(|p| p.prizes.as_slice()),
        lost: [&[]; 2],
    };
    let defs: Vec<_> = piles.iter().flat_map(|p| p.defs.iter().copied()).collect();
    let id = s
        .env
        .begin_live_main_with_history(ctx, &defs, &snapshot, history)?;
    // The public encoder sorts hand rows by definition and printing. Root
    // options must instead point back into the supplied live hand.
    let hand = &piles[active as usize].hand;
    let mut order: Vec<_> = (0..hand.len() as i32).collect();
    order.sort_by_key(|&i| hand[i as usize]);
    s.live_hands.insert(id, (ctx, order));
    Ok(id)
}

/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_begin_live_main(
    search: *mut c_void,
    ctx: u32,
    snap: *const PrizelineLiveMainSnapshotC,
    out: *mut i64,
) -> i32 {
    unsafe { begin_live_root(search, ctx, snap, None, 0, None, out) }
}

/// Import a live position with the public KO history and named ability usage for both seats.
/// # Safety
/// All buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_begin_live_main_with_history(
    search: *mut c_void,
    ctx: u32,
    snap: *const PrizelineLiveMainSnapshotC,
    history: *const PrizelineLiveMainHistoryC,
    out: *mut i64,
) -> i32 {
    unsafe { begin_live_root(search, ctx, snap, Some(history), 0, None, out) }
}

/// Import a settled position including the public traits of the supporter played this turn.
/// # Safety
/// All buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_begin_live_main_with_turn_history(
    search: *mut c_void,
    ctx: u32,
    snap: *const PrizelineLiveMainSnapshotC,
    history: *const PrizelineLiveMainHistoryC,
    played_supporter_traits: u32,
    out: *mut i64,
) -> i32 {
    unsafe {
        begin_live_root(
            search,
            ctx,
            snap,
            Some(history),
            played_supporter_traits,
            None,
            out,
        )
    }
}

/// Import a settled position including verified 1-turn public lasting locks (`ItemLock`, `CantRetreat`).
/// # Safety
/// All buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_begin_live_main_with_effects(
    search: *mut c_void,
    ctx: u32,
    snap: *const PrizelineLiveMainSnapshotC,
    history: *const PrizelineLiveMainHistoryC,
    played_supporter_traits: u32,
    effects: *const PrizelineLiveMainEffectsC,
    out: *mut i64,
) -> i32 {
    unsafe {
        begin_live_root(
            search,
            ctx,
            snap,
            if history.is_null() { None } else { Some(history) },
            played_supporter_traits,
            if effects.is_null() { None } else { Some(effects) },
            out,
        )
    }
}

/// Mark up to one unrevealed hand copy of `seat` on `node` for each `card_defs[i]` as publicly
/// revealed (`REVEAL_PUBLIC | reveal_bit_for(seat.opponent())`), so `honest=true` `step_many`
/// resampling pins those cards in `seat`'s hand while still permuting unrevealed cards.
/// Writes the number of copies newly marked to `out_marked`.
/// # Safety
/// All nonempty buffers must satisfy the crate-level allocation and access contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_search_mark_revealed_hand(
    search: *mut c_void,
    node: i64,
    seat_raw: i32,
    card_defs: *const u16,
    n_cards: u32,
    out_marked: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            SEARCH.with(search, |s| {
                let owner = seat(seat_raw)?;
                let out = g.output(out_marked, 1)?;
                let raw_defs = g.read(card_defs, n_cards as usize)?;
                let mut defs = Vec::with_capacity(raw_defs.len());
                for &d in raw_defs {
                    if usize::from(d) >= s.env.catalog().card_defs().len() {
                        return Err(Error::UnsupportedCard { def_id: d });
                    }
                    defs.push(CardDefId(d));
                }
                let marked = s.env.mark_revealed_hand(node, owner, &defs)?;
                out.set(u32::try_from(marked).map_err(|_| invalid("marked count overflow"))?)
            })
        })
    }
}

unsafe fn begin_live_root(
    search: *mut c_void,
    ctx: u32,
    snap: *const PrizelineLiveMainSnapshotC,
    history: Option<*const PrizelineLiveMainHistoryC>,
    played_supporter_traits: u32,
    effects: Option<*const PrizelineLiveMainEffectsC>,
    out: *mut i64,
) -> i32 {
    unsafe {
        boundary(|g| {
            SEARCH.with(search, |s| {
                let out = g.output(out, 1)?;
                let snap = g.one(snap)?;
                let extra = history.map(|p| g.one(p)).transpose()?.unwrap_or_default();
                let effs = effects.map(|p| g.one(p)).transpose()?.unwrap_or_default();
                out.set(live_main(g, s, ctx, snap, extra, played_supporter_traits, effs)?)
            })
        })
    }
}
