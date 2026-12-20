//! Auto-rendered human-readable card text derived purely from compiled bytecode IR.
//!
//! Strictly IP-free: generates deterministic English prose directly from generic
//! `CompiledProgram` instructions and preconditions with zero hardcoded or copied card text.

use prizeline_core::bytecode::{DamageScale, HostLockKind, TopDeckRest};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED,
    CardFilter, CompiledProgram, Condition, EffectKind, Element, Instr, PickDest, PickZone,
    RelSeat, Stage,
};

/// Render a human-readable description of `prog` purely from its bytecode IR.
pub fn render_program_text(prog: &CompiledProgram) -> String {
    let mut parts: Vec<String> = Vec::new();

    if !prog.preconditions.is_empty() {
        let conds: Vec<String> = prog
            .preconditions
            .iter()
            .map(|c| render_condition(*c))
            .collect();
        parts.push(format!("Requires: {}.", conds.join("; ")));
    }

    if !prog.any_preconditions.is_empty() {
        let alternatives: Vec<_> = prog
            .any_preconditions
            .iter()
            .copied()
            .map(render_condition)
            .collect();
        parts.push(format!(
            "Requires at least one of the following: {}.",
            alternatives.join(" or ")
        ));
    }

    let body = render_slice(&prog.instrs, 0, prog.instrs.len());
    if !body.is_empty() {
        parts.push(body);
    }

    if parts.is_empty() {
        "No effect.".to_string()
    } else {
        parts.join(" ")
    }
}

/// Render a `Condition` predicate into plain English.
pub fn render_condition(cond: Condition) -> String {
    match cond {
        Condition::FirstTurnOnly => "this is your first turn".into(),
        Condition::StadiumMatches(filter) => format!("a Stadium matching {filter:?} is in play"),
        Condition::ActiveMatches { seat, filter } => format!("{} Active matches {}", seat_possessive(seat), render_board_filter(filter)),
        Condition::HostMatches(f) => format!("this creature matches {}", render_board_filter(f)),
        Condition::HostRemainingHpAtMost(n) => format!("this creature has at most {n} HP remaining"),
        Condition::HandSize { seat, cmp, n } => {
            use prizeline_core::bytecode::Comparison;
            let relation = match cmp { Comparison::Lt => "less than", Comparison::Eq => "exactly", Comparison::Gt => "more than" };
            format!("{} hand contains {relation} {n} cards", seat_possessive(seat))
        }
        Condition::SupporterPlayedThisTurn { trait_mask } => format!("played a matching supporter this turn ({trait_mask:#x})"),
        Condition::AttackUsedLastOwnTurn {def,slot} => format!("attack {} of definition {} was used last turn",slot,def.0),
        Condition::AttackUnusedLastOwnTurn {def,slot} => format!("attack {} of definition {} was unused last turn",slot,def.0),
        Condition::HostMovedToActiveThisTurn => "this creature moved from bench to active this turn".into(),
        Condition::HandSizesEqual => "both players have the same number of cards in hand".into(),
        Condition::OwnActiveMatches(f) => format!("your Active matches {}", render_board_filter(f)),
        Condition::AllOwnBoardMatch(f) => format!("every creature you have in play matches {}", render_board_filter(f)),
        Condition::HostDamageCountersAtLeast(n) => format!("this creature has at least {n} damage counters"),
        Condition::HandSizeExactExcludingSelf(n) => format!("you have exactly {n} other cards in hand"),
        Condition::OppAttackDamageKoLastTurn => "one of your creatures was knocked out by attack damage during the opponent's previous turn".into(),
        Condition::OwnActiveHasAbilityWithTrait(mask) => format!("your Active has an enabled ability and trait mask {mask:#x}"),
        Condition::OppAttackDamageKoLastTurnWithTrait(mask) => format!("attack damage knocked out an allied creature with trait mask {mask:#x} during the previous opposing turn"),
        Condition::OppKoLastTurnWithTrait(mask) => format!("one of your creatures with trait mask {mask:#x} was knocked out during the opponent's previous turn"),
        Condition::OppActiveHasRuleBox => "opponent's Active creature has a rule box".into(),
        Condition::StadiumInPlay => "a Stadium is in play".into(),
        Condition::HostHasSpecialCondition => "this creature has a special condition".into(),
        Condition::LastCountAtLeast(n) => format!("the previous count is at least {n}"),
        Condition::BoardCountAtLeast { seat, filter, min } => format!("{} board has at least {min} matching {}", seat_possessive(seat), render_board_filter(filter)),
        Condition::OppActiveHasSpecialCondition => "the opposing Active has a special condition".into(),
        Condition::OppActiveDamageCountersEqual(n) => format!("the opposing Active has exactly {n} damage counters"),
        Condition::OppKoLastTurn => {
            "opponent knocked out 1 of your creatures on their last turn".to_string()
        }
        Condition::MorePrizesThanOpp => "you have more Prize cards remaining than opponent".to_string(),
        Condition::OppPrizesAtMost(n) => {
            format!("opponent has at most {n} {}", plural(n as usize, "Prize card", "Prize cards"))
        }
        Condition::OwnPrizesEqual(n) => {
            format!("you have exactly {n} {}", plural(n as usize, "Prize card", "Prize cards"))
        }
        Condition::HostHasEnergy(elem) => {
            format!("this creature has {} Energy attached", render_element(elem))
        }
        Condition::HostHasElement(elem) => {
            format!("this creature is {} type", render_element(elem))
        }
        Condition::HasHandDiscardable(n) => {
            format!("you have at least {n} other {} in hand", plural(n as usize, "card", "cards"))
        }
        Condition::HandNonEmpty(seat) => format!("{} hand is not empty", seat_possessive(seat)),
        Condition::HasBenchSpace(seat) => format!("{} open Bench space", seat_has(seat)),
        Condition::HasBenchCreature(seat) => {
            format!("{} at least 1 Benched creature", seat_has(seat))
        }
        Condition::HasZoneMatching {
            seat,
            zone,
            filter,
            min,
        } => format!(
            "{} has at least {min} {} matching {}",
            seat_zone(seat, zone),
            plural(min as usize, "card", "cards"),
            render_card_filter(filter)
        ),
        Condition::HasBoardMatching { seat, filter } => format!(
            "{} a {} in play",
            seat_has(seat),
            render_board_filter(filter)
        ),
        Condition::CanSearchAndEvolveFromDeck => "you have an eligible Basic creature in play and a nonempty deck".into(),
        Condition::CanEvolutionSkip => {
            "you can evolve a Basic creature directly into a matching Stage 2 creature from your hand"
                .to_string()
        }
        Condition::DeckNonEmpty(seat) => format!("{} deck is not empty", seat_possessive(seat)),
        Condition::LastCountPositive => "the previous draw or shuffle moved at least 1 card".to_string(),
        Condition::HostIsActive => "this creature is in the Active slot".into(),
        Condition::HostHasCondition(mask) => {
            format!("this creature is {}", render_special_conditions(mask))
        }
        Condition::HostDamaged => "this creature has any damage counters on it".into(),
        Condition::HandSizeBelow(n) => format!("you have fewer than {n} cards in hand"),
        Condition::OppPrizesEqual(n) => format!("opponent has exactly {n} Prize cards remaining"),
        Condition::HostExtraEnergyAtLeast(n) => {
            format!("this creature has at least {n} extra Energy attached")
        }
        Condition::HostAttachedEnergyCardsAtLeast { filter, min } => format!(
            "this creature has at least {min} attached {}",
            render_card_filter(filter)
        ),
        Condition::HostEnergyUnitsAtLeast { element, min } => match element {
            Some(e) => format!(
                "this creature has at least {min} {} Energy units attached",
                render_element(e)
            ),
            None => format!("this creature has at least {min} Energy units attached"),
        },
        Condition::CanMoveEnergy { src, dst, energy } => format!(
            "you can move {} from {} to {}",
            render_card_filter(energy),
            render_board_filter(src),
            render_board_filter(dst),
        ),
        Condition::HandAtMostBoardMatching { seat, filter } => format!(
            "your hand has at most as many cards as {} has {}",
            if seat == RelSeat::Actor { "you" } else { "your opponent" },
            render_board_filter(filter),
        ),
        Condition::CanSearchEvolution { target, card, .. } => format!(
            "your deck is nonempty and you have {} that can evolve into {}",
            render_board_filter(target),
            render_card_filter(card),
        ),
    }
}

/// Render a `CardFilter` into plain English.
pub fn render_card_filter(filter: CardFilter) -> String {
    match filter {
        CardFilter::Pred(id) => format!("catalog predicate {id}"),
        CardFilter::BasicEnergyOfElement(e) => format!("Basic {} Energy", render_element(e)),
        CardFilter::BasicEnergyOfEitherElement(a, b) => format!(
            "Basic {} or Basic {} Energy",
            render_element(a),
            render_element(b)
        ),
        CardFilter::BasicCreatureOrBasicEnergyOfElement(e) => format!(
            "Basic {} creature or Basic {} Energy",
            render_element(e),
            render_element(e)
        ),
        CardFilter::CreatureWithTraitOrBasicEnergyOfElement(mask, e) => format!(
            "creature with a trait in mask {mask:#x} or Basic {} Energy",
            render_element(e)
        ),
        CardFilter::CreatureOfElement(e) => format!("{} creature", render_element(e)),
        CardFilter::EvolutionOfElement(e) => format!("Evolution {} creature", render_element(e)),
        CardFilter::CreatureOrStadiumOfElement(e) => {
            format!("{} creature or Stadium card", render_element(e))
        }
        CardFilter::CreatureOrBasicEnergyOfElement(e) => format!(
            "{} creature or Basic {} Energy",
            render_element(e),
            render_element(e)
        ),
        CardFilter::SpecialEnergy => "Special Energy card".to_string(),
        CardFilter::EnergyProviding(e) => format!("{} Energy", render_element(e)),
        CardFilter::RuleBoxCreature => "creature with a rule box".into(),
        CardFilter::Tool => "Tool card".into(),
        CardFilter::Stadium => "Stadium card".into(),
        CardFilter::HasTrait(mask) => format!("card with a trait in mask {mask:#x}"),
        CardFilter::HasSpecies(id) => format!("card of species {id}"),
        CardFilter::BasicCreatureWithTrait(mask) => format!("Basic creature with a trait in mask {mask:#x}"),
        CardFilter::CreatureWithTrait(mask) => format!("creature with a trait in mask {mask:#x}"),
        CardFilter::SupporterWithTrait(mask) => format!("Supporter with a trait in mask {mask:#x}"),
        CardFilter::SupporterOrStadium => "Supporter or Stadium".into(),
        CardFilter::BasicCreatureMaxHpOfElement { element, max_hp } => format!("Basic {} creature with at most {max_hp} HP", render_element(element)),
        CardFilter::SameSpeciesAsSource => "card of the same species as the source".into(),
        CardFilter::Any => "card".to_string(),
        CardFilter::AnyCreature => "creature".to_string(),
        CardFilter::BasicCreature { max_hp: None } => "Basic creature".to_string(),
        CardFilter::BasicCreature { max_hp: Some(hp) } => {
            format!("Basic creature with {hp} HP or less")
        }
        CardFilter::BasicCreatureOfElement { element } => {
            format!("Basic {} creature", render_element(element))
        }
        CardFilter::StageCreature { stage } => {
            format!("{} creature", render_stage(stage))
        }
        CardFilter::EvolutionCreature => "Evolution creature".to_string(),
        CardFilter::NonRuleBoxCreature => "non-Rule-Box creature".to_string(),
        CardFilter::NonRuleBoxOrBasicEnergy => "non-Rule-Box creature or Basic Energy".to_string(),
        CardFilter::CreatureOrBasicEnergy => "creature or Basic Energy".to_string(),
        CardFilter::AnyTrainer => "Trainer card".to_string(),
        CardFilter::Item => "Item card".to_string(),
        CardFilter::Supporter => "Supporter card".to_string(),
        CardFilter::BasicEnergy => "Basic Energy card".to_string(),
        CardFilter::AnyEnergy => "Energy card".to_string(),
    }
}

/// Render a `BoardFilter` into plain English.
pub fn render_board_filter(filter: BoardFilter) -> String {
    match filter {
        BoardFilter::Pred(id) => format!("catalog predicate {id}"),
        BoardFilter::EvolutionOfElement(elem) => format!("{} Evolution creature", render_element(elem)),
        BoardFilter::ActiveAndRuleBox => "Active creature with a rule box".into(),
        BoardFilter::ActiveWithTrait(mask) => format!("Active creature with a trait in mask {mask:#x}"),
        BoardFilter::BenchAndRuleBox => "Benched creature with a rule box".into(),
        BoardFilter::TwoSpecies(a, b) => format!("creature of species {a} or {b}"),
        BoardFilter::BasicWithTrait(mask) => format!("Basic creature with a trait in mask {mask:#x}"),
        BoardFilter::HostOnly => "this creature".to_string(),
        BoardFilter::RuleBox => "creature with a rule box".into(),
        BoardFilter::HasTrait(mask) => format!("creature with a trait in mask {mask:#x}"),
        BoardFilter::HasSpecies(id) => format!("creature of species {id}"),
        BoardFilter::BenchOfElement(e) => format!("Benched {} creature", render_element(e)),
        BoardFilter::BenchAndNonRuleBox => "Benched creature without a rule box".into(),
        BoardFilter::Tera => "creature with the bench damage shield trait".into(),
        BoardFilter::Any => "creature".to_string(),
        BoardFilter::ActiveOnly => "Active creature".to_string(),
        BoardFilter::BenchOnly => "Benched creature".to_string(),
        BoardFilter::Basic => "Basic creature".to_string(),
        BoardFilter::Stage1 => "Stage 1 creature".to_string(),
        BoardFilter::Stage2 => "Stage 2 creature".to_string(),
        BoardFilter::Damaged => "damaged creature".to_string(),
        BoardFilter::HasElement(elem) => format!("{} creature", render_element(elem)),
        BoardFilter::HasAttachedEnergy {
            special_only: false,
        } => "creature with Energy attached".to_string(),
        BoardFilter::HasAttachedEnergy { special_only: true } => {
            "creature with Special Energy attached".to_string()
        }
        BoardFilter::Evolution => "Evolution creature".into(),
        BoardFilter::RuleBoxWithoutTrait(mask) => {
            format!("creature with a rule box and no trait in mask {mask:#x}")
        }
        BoardFilter::HasTraitAndElement(mask, elem) => format!(
            "{} creature with a trait in mask {mask:#x}",
            render_element(elem)
        ),
        BoardFilter::HasTool => "creature with a Tool attached".into(),
        BoardFilter::BenchWithTrait(mask) => {
            format!("Benched creature with a trait in mask {mask:#x}")
        }
        BoardFilter::BenchOfElementExcludingSourceSpecies(elem) => format!(
            "Benched {} creature of a different species",
            render_element(elem)
        ),
        BoardFilter::DamagedWithTrait(mask) => {
            format!("damaged creature with a trait in mask {mask:#x}")
        }
        BoardFilter::BenchHasSpecies(id) => format!("Benched creature of species {id}"),
        BoardFilter::DamagedActiveWithMinEnergy(min_e) => {
            format!("damaged Active creature with at least {min_e} Energy attached")
        }
        BoardFilter::EvolvedOfElement(e) => format!("evolved {} creature", render_element(e)),
    }
}

fn render_slice(instrs: &[Instr], start: usize, end: usize) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut pc = start;

    while pc < end {
        match instrs[pc] {
            Instr::Noop => {
                pc += 1;
            }
            Instr::Halt => {
                if pc + 1 != instrs.len() {
                    parts.push("Stop.".to_string());
                }
                pc += 1;
            }
            Instr::FlipCoinJump { on_tails_pc } => {
                let tails = on_tails_pc as usize;
                if tails > pc && tails <= end {
                    // Check for two-branch coin flip: [FlipCoinJump -> tails] [heads] [Jump -> join] [tails]
                    if tails > pc + 1
                        && let Instr::Jump { target_pc } = instrs[tails - 1]
                    {
                        let join = target_pc as usize;
                        if join > tails
                            && join <= end
                            && is_self_contained(instrs, pc + 1, tails - 1)
                            && is_self_contained(instrs, tails, join)
                        {
                            let heads_text = render_slice(instrs, pc + 1, tails - 1);
                            let tails_text = render_slice(instrs, tails, join);
                            match (heads_text.is_empty(), tails_text.is_empty()) {
                                (false, false) => parts.push(format!(
                                    "Flip a coin. If heads: {heads_text} If tails: {tails_text}"
                                )),
                                (false, true) => {
                                    parts.push(format!("Flip a coin. If heads: {heads_text}"));
                                }
                                (true, false) => {
                                    parts.push(format!("Flip a coin. If tails: {tails_text}"));
                                }
                                (true, true) => parts.push("Flip a coin.".to_string()),
                            }
                            pc = join;
                            continue;
                        }
                    }

                    // Single heads-only branch: [FlipCoinJump -> tails] [heads]
                    if is_self_contained(instrs, pc + 1, tails) {
                        let heads_text = render_slice(instrs, pc + 1, tails);
                        if heads_text.is_empty() {
                            parts.push("Flip a coin.".to_string());
                        } else {
                            parts.push(format!("Flip a coin. If heads: {heads_text}"));
                        }
                        pc = tails;
                        continue;
                    }
                }
                parts.push(format!("Flip a coin; if tails, skip to step {on_tails_pc}."));
                pc += 1;
            }
            Instr::JumpIf { cond, target_pc } => {
                let target = target_pc as usize;
                if target > pc && target <= end {
                    // Pattern A (`when`): JumpIf -> pc+2, Jump -> join, [then_body]
                    if target == pc + 2
                        && let Instr::Jump { target_pc: join_u16 } = instrs[pc + 1]
                    {
                        let join = join_u16 as usize;
                        if join >= target
                            && join <= end
                            && is_self_contained(instrs, target, join)
                        {
                            let then_text = render_slice(instrs, target, join);
                            if !then_text.is_empty() {
                                parts.push(format!("If {}: {then_text}", render_condition(cond)));
                            }
                            pc = join;
                            continue;
                        }
                    }

                    // Pattern B (`if_else`): JumpIf -> target, [else_body], Jump -> join, [then_body]
                    if target > pc + 1
                        && let Instr::Jump { target_pc: join_u16 } = instrs[target - 1]
                    {
                        let join = join_u16 as usize;
                        if join >= target
                            && join <= end
                            && is_self_contained(instrs, pc + 1, target - 1)
                            && is_self_contained(instrs, target, join)
                        {
                            let then_text = render_slice(instrs, target, join);
                            let else_text = render_slice(instrs, pc + 1, target - 1);
                            match (then_text.is_empty(), else_text.is_empty()) {
                                (false, false) => parts.push(format!(
                                    "If {}: {then_text} Otherwise: {else_text}",
                                    render_condition(cond)
                                )),
                                (false, true) => {
                                    parts.push(format!("If {}: {then_text}", render_condition(cond)));
                                }
                                (true, false) => parts.push(format!(
                                    "Unless {}: {else_text}",
                                    render_condition(cond)
                                )),
                                (true, true) => {}
                            }
                            pc = join;
                            continue;
                        }
                    }

                    // Pattern C (`unless`): JumpIf -> target, [body]
                    if is_self_contained(instrs, pc + 1, target) {
                        let body_text = render_slice(instrs, pc + 1, target);
                        if !body_text.is_empty() {
                            parts.push(format!("Unless {}: {body_text}", render_condition(cond)));
                        }
                        pc = target;
                        continue;
                    }
                }
                parts.push(format!(
                    "If {}, skip to step {target_pc}.",
                    render_condition(cond)
                ));
                pc += 1;
            }
            Instr::Jump { target_pc } => {
                parts.push(format!("Skip to step {target_pc}."));
                pc += 1;
            }
            other => {
                if let Some(line) = render_leaf_instr(other) {
                    parts.push(line);
                }
                pc += 1;
            }
        }
    }

    parts.join(" ")
}

/// Returns true iff every forward jump inside `start..end` stays strictly within `start..=end`.
fn is_self_contained(instrs: &[Instr], start: usize, end: usize) -> bool {
    if start > end || end > instrs.len() {
        return false;
    }
    for (pc, &instr) in instrs.iter().enumerate().take(end).skip(start) {
        let target = match instr {
            Instr::ChooseMode { count, jump_targets, .. } => {
                if jump_targets[..usize::from(count.min(3))].iter().any(|&target| usize::from(target) <= pc || usize::from(target) > end) { return false; }
                continue;
            }
            Instr::Jump { target_pc }
            | Instr::JumpIf { target_pc, .. }
            | Instr::FlipCoinJump {
                on_tails_pc: target_pc,
            } => target_pc as usize,
            _ => continue,
        };
        if target <= pc || target > end {
            return false;
        }
    }
    true
}

fn render_leaf_instr(instr: Instr) -> Option<String> {
    let text = match instr {
        Instr::Noop
        | Instr::Halt
        | Instr::Jump { .. }
        | Instr::JumpIf { .. }
        | Instr::FlipCoinJump { .. } => return None,
        Instr::Draw { seat, count } => match seat {
            RelSeat::Actor => format!("Draw {count} {}.", plural(count as usize, "card", "cards")),
            RelSeat::Opponent => format!(
                "Opponent draws {count} {}.",
                plural(count as usize, "card", "cards")
            ),
        },
        Instr::ShuffleHandIntoDeck { seat } => match seat {
            RelSeat::Actor => "Shuffle your hand into your deck.".to_string(),
            RelSeat::Opponent => "Opponent shuffles their hand into their deck.".to_string(),
        },
        Instr::ShuffleHandToBottomDeck { seat } => match seat {
            RelSeat::Actor => {
                "Shuffle your hand and put it on the bottom of your deck.".to_string()
            }
            RelSeat::Opponent => {
                "Opponent shuffles their hand and puts it on the bottom of their deck.".to_string()
            }
        },
        Instr::ShuffleDeck { seat } => match seat {
            RelSeat::Actor => "Shuffle your deck.".to_string(),
            RelSeat::Opponent => "Opponent shuffles their deck.".to_string(),
        },
        Instr::TopDeckSplit { look } => {
            if look == 1 {
                "Look at the top card of your deck and put it into your hand.".to_string()
            } else {
                format!(
                    "Look at the top {look} cards of your deck, put 1 into your hand, and put the rest on the bottom of your deck."
                )
            }
        }
        Instr::RevealOppHand { active: true } => "Reveal opponent's hand.".to_string(),
        Instr::RevealOppHand { active: false } => "End reveal of opponent's hand.".to_string(),
        Instr::ChooseBoardSlot { seat, filter } => format!(
            "Choose 1 {} on {} board.",
            render_board_filter(filter),
            seat_possessive(seat)
        ),
        Instr::PickFromZone {
            zone_owner,
            src,
            filter,
            min,
            max,
            distinct_elements,
            dest,
            reveal_public,
        } => render_pick_from_zone(
            zone_owner,
            src,
            filter,
            min,
            max,
            distinct_elements,
            dest,
            reveal_public,
        ),
        Instr::DealScaledDamage { base, per_unit, scale, ignore_defender_effects }
        | Instr::DealScaledDamageOpts { base, per_unit, scale, ignore_defender_effects, .. } => {
            let units = match scale {
                DamageScale::None => String::new(),
                DamageScale::LastCount => format!(" plus {per_unit} times the previous count"),
                DamageScale::BoardCount(seat, filter) => format!(" plus {per_unit} per {} on {} board", render_board_filter(filter), seat_possessive(seat)),
                DamageScale::ZoneCount(seat, zone, filter) => format!(" plus {per_unit} per {} in {}", render_card_filter(filter), seat_zone(seat, zone)),
                DamageScale::BothBenchCount => format!(" plus {per_unit} per Benched creature (both players)"),
                DamageScale::BothActivesAttachedEnergy => format!(" plus {per_unit} per Energy attached to both Active creatures"),
                DamageScale::HostEnergyOfElement(e) => format!(" plus {per_unit} per matching Energy unit on the host ({e:?})"),
                DamageScale::HostEnergyCardsProviding(e) => format!(" plus {per_unit} per attached Energy card providing {e:?} on the host"),
                DamageScale::BoardDamageCounters(s, f) => format!(" plus {per_unit} per damage counter on {} matching {}", seat_possessive(s), render_board_filter(f)),
                DamageScale::OppActiveDamageCounters => format!(" plus {per_unit} per damage counter on the opposing Active"),
                DamageScale::HandSize(s) => format!(" plus {per_unit} per card in {} hand", seat_possessive(s)),
                DamageScale::BoardEnergy { seat, filter, element } => format!(" plus {per_unit} per matching Energy unit ({element:?}) on {} matching {}", seat_possessive(seat), render_board_filter(filter)),
                DamageScale::OppActiveRetreatCost => format!(" plus {per_unit} per unit of the opposing Active's retreat cost"),
                DamageScale::HostDamageCounters => format!(" plus {per_unit} per damage counter on this creature"),
                DamageScale::OppPrizesTaken => format!(" plus {per_unit} per Prize card your opponent has taken"),
                DamageScale::OwnBoardEnergyOfElement(elem) => format!(
                    " plus {per_unit} per {}Energy attached to your creatures",
                    elem.map_or_else(String::new, |e| format!("{} ", render_element(e)))
                ),
                DamageScale::OppActiveAttachedEnergy => {
                    format!(" plus {per_unit} per Energy attached to opponent's Active creature")
                }
                DamageScale::OwnBoardEnergyOfTwoElements(e1, e2) => format!(
                    " plus {per_unit} per {} or {} Energy attached to your creatures",
                    render_element(e1),
                    render_element(e2)
                ),
            };
            let bypass = if ignore_defender_effects { ", ignoring effects on the defender" } else { "" };
            let weakness = if matches!(instr, Instr::DealScaledDamageOpts { apply_weakness: false, .. }) { ", ignoring weakness" } else { "" };
            let resistance = if matches!(instr, Instr::DealScaledDamageOpts { apply_resistance: false, .. }) { ", ignoring resistance" } else { "" };
            format!("Deal {base} damage{units}{weakness}{resistance}{bypass}.")
        }
        Instr::FlipCoinsUntilTails => "Flip until tails and count the heads.".into(),
        Instr::DrawPerLastCount { per_card } => format!("Draw {per_card} cards per unit of the previous count."),
        Instr::HealActivePerLastCount { per_card } => format!("Heal your Active creature by {per_card} per unit of the previous count."),
        Instr::SelfKoHost => "Knock out this creature.".into(),
        Instr::PlaceCountersOnChosenOppSlot { counters } => format!("Place {counters} counters on one opposing creature."),
        Instr::PlaceCountersOnSeatActive { seat, counters } => format!("Place {counters} counters on {} Active creature.", seat_possessive(seat)),
        Instr::MoveOppActiveEnergyToBench => "Move an Energy from the opposing Active to an opposing Benched creature.".into(),
        Instr::DiscardHandExactly { seat, count } => format!("{} chooses and discards {count} cards from hand.", seat_possessive(seat)),
        Instr::RevealTopToBench {seat,look,max,filter} => format!("Reveal the top {look} cards of {} deck, place up to {max} matching {} on their owner's Bench, then shuffle the rest into that deck.",seat_possessive(seat),render_card_filter(filter)),
        Instr::DrawUntilScaledHandSize {base,scale} => format!("Draw until your hand size reaches {base} plus {scale:?}."),
        Instr::DrawUntilBoardCount { seat, filter } => format!("Draw until your hand size equals the number of {} on {} board.", render_board_filter(filter), seat_possessive(seat)),
        Instr::DiscardTopDeckCountMatching { seat, count, filter } => format!("Discard the top {count} cards of {} deck and count the {} discarded.", seat_possessive(seat), render_card_filter(filter)),
        Instr::DiscardHandDownTo { seat, target_size } => format!(
            "The owner of {} hand discards cards of their choice until {target_size} remain.", seat_possessive(seat)
        ),
        Instr::DiscardOwnBoardEnergyFiltered { filter, board_filter, min, max } => format!(
            "Discard {min} to {max} {} attached to your {}.", render_card_filter(filter), render_board_filter(board_filter)
        ),
        Instr::HitWithEnergyDiscard { damage, units, element, choose_target } => {
            let kind = element.map_or_else(String::new, |e| format!("{} ", render_element(e)));
            let target = if choose_target { "one opposing creature" } else { "the opposing Active" };
            let unit = if units == 1 { "unit" } else { "units" };
            format!("Select {units} {kind}Energy {unit} on this creature. Deal {damage} damage to {target}, then discard the selected cards.")
        }
        Instr::DiscardHostEnergyByUnits {
            min_units,
            element,
            to_deck,
        } => {
            let verb = if to_deck { "Shuffle" } else { "Discard" };
            let dest = if to_deck { " into the deck" } else { "" };
            match element {
                Some(e) => format!(
                    "{verb} {min_units} {} Energy units from this creature{dest}.",
                    render_element(e)
                ),
                None => format!("{verb} {min_units} Energy units from this creature{dest}."),
            }
        }
        Instr::MoveHostEnergyUnitsToChosenBench { units } => format!("Move {units} Energy units from this creature to one Benched creature."),
        Instr::MoveOppEnergyBetweenOppSlots => "Move one attached Energy between two opposing creatures.".into(),
        Instr::MoveAttachedEnergyFiltered { element } => format!("Move one Energy providing {} between two of your creatures.", render_element(element)),
        Instr::HealBoardFiltered { filter, amount } => format!("Heal {amount} damage from each of your {}.", render_board_filter(filter)),
        Instr::SearchAndEvolveHostFromDeck => "Search your deck for an evolution of this host, evolve it, then shuffle your deck.".into(),
        Instr::ClearHostConditions => "Clear all special conditions on this host.".into(),
        Instr::SearchAndEvolveFromDeck => "Search your deck to evolve an eligible Basic creature, then optionally evolve it again. Shuffle your deck.".into(),
        Instr::SwapHostWithDeckCard { filter } => format!("Replace this creature with a matching {} from your deck, then shuffle.", render_card_filter(filter)),
        Instr::ActOnAttacker { action } => format!("Apply {action:?} to the attacking creature."),
        Instr::SlotOp { target, action } => format!("Apply {action:?} to {target:?}."),
        Instr::BounceSlots { seat, filter, count, all_except_chosen, to_deck } => {
            let affected = if all_except_chosen { "other matching" } else { "chosen" };
            let zone = if to_deck { "deck, then shuffle" } else { "hand" };
            format!("Choose {count} matching creatures ({seat:?}, {filter:?}). Return the {affected} creatures and attached cards to their owner's {zone}.")
        }
        Instr::SearchEvolution { target, card, .. } => format!("Search the deck for a matching evolution ({card:?}) of a creature matching {target:?}."),
        Instr::MoveEnergyBetween { src, dst, energy, max } => format!("Move up to {max} matching Energy ({energy:?}) from {src:?} to {dst:?}."),
        Instr::TargetedHits(hits) => format!("Apply {:?} to matching {:?} creatures ({:?}).", hits.kind, hits.seat, hits.filter),
        Instr::ApplySlotLock { target, kind, turns_ahead } => format!("Apply {kind:?} to {target:?} until turn +{turns_ahead}."),
        Instr::CopyOppAttack {filter} => format!("Copy an attack of a matching opposing Active ({filter:?})."),
        Instr::CopyLastDiscardedAttack {filter} => format!("Copy an attack of the card just discarded from the deck if it matches {filter:?}."),
        Instr::GuessHiddenStat => "Announce the species of a creature in your hand. After the opponent guesses its HP, reveal it and record whether the guess was correct.".into(),
        Instr::SearchDeckTripleToHand { filters } => format!(
            "Search your deck for up to one of each category ({} / {} / {}). Reveal your selections together, add them to hand, and shuffle.",
            render_card_filter(filters[0]), render_card_filter(filters[1]), render_card_filter(filters[2])
        ),
        Instr::SearchDeckPairToHand { first, second } => format!(
            "Search your deck for up to one {} and up to one {}. Reveal your selections together, add them to hand, and shuffle.", render_card_filter(first), render_card_filter(second)
        ),
        Instr::MoveAttachedEnergy { basic_only } => format!("Move an attached {}Energy between two of your creatures.", if basic_only { "Basic " } else { "" }),
        Instr::TopDeckPick {
            look,
            min,
            max,
            filter,
            rest_dest,
            reveal_public,
            dest,
        } => {
            let rest = match rest_dest {
                TopDeckRest::Bottom => "put the rest on the bottom",
                TopDeckRest::Discard => "discard the rest",
                TopDeckRest::ShuffleIntoDeck => "shuffle the rest into the deck",
                TopDeckRest::ShuffleToBottom => "shuffle the rest and put them on the bottom",
            };
            let rev = if reveal_public { ", reveal it," } else { "" };
            let dest_str = match dest {
                PickDest::AttachToHost => "attached to this creature",
                PickDest::AttachToChosenActorSlots => "attached to your creatures",
                _ => "into hand",
            };
            format!("Look at the top {look} cards. Take {min} to {max} matching {}{rev} {dest_str} and {rest}.", render_card_filter(filter))
        }
        Instr::DiscardStadium => "Discard the Stadium in play.".into(),
        Instr::DiscardAllAttachments { seat, tools, special_energy } => {
            let what = match (tools, special_energy) {
                (true, true) => "Tools and Special Energy",
                (true, false) => "Tools",
                (false, true) => "Special Energy",
                (false, false) => "nothing",
            };
            format!("Discard all {what} attached to each of {} creatures.", seat_possessive(seat))
        }
        Instr::DevolveOwnSlot { element } => format!(
            "Devolve one of your {}creatures by returning any number of evolution cards on it to your hand (it cannot evolve during this turn).",
            element.map_or_else(String::new, |e| format!("{} ", render_element(e)))
        ),
        Instr::ApplyHostLock { kind, turns_ahead } => {
            let effect = match kind {
                HostLockKind::PreventDamageAndEffects => "Prevent opposing attack damage and effects on this creature".to_string(),
                HostLockKind::CantAttack => "This creature cannot attack".to_string(),
                HostLockKind::CantUseAttackSlot => "This creature cannot use this attack".to_string(),
                HostLockKind::CantRetreatOppActive => "The opposing Active cannot retreat".to_string(),
                HostLockKind::OppOutgoingDamagePenalty(amt) => format!("The opposing Active deals {amt} less attack damage"),
                HostLockKind::NoWeakness => "Ignore weakness".into(),
                HostLockKind::IncreaseDamageTaken(amount) => format!("Increase incoming attack damage by {amount}"),
                HostLockKind::RetaliateCounters(n) => format!("If this creature is damaged by an opposing attack (even if Knocked Out), put {n} damage counters on the attacking creature"),
                HostLockKind::PreventDamageAndEffectsFromFilter(filter) => format!("Prevent damage and effects from matching attackers ({filter:?})"),
                HostLockKind::PreventDamageFromBasic => "Prevent damage to this creature from Basic attackers".into(),
                HostLockKind::PreventDamageFromEvolution => "Prevent damage to this creature from Evolution attackers".into(),
                HostLockKind::ReduceDamageTaken(amt) => format!("This creature takes {amt} less damage from attacks"),
            };
            format!("{effect} (duration +{turns_ahead} turns).")
        }
        Instr::AddTurnDamageBoost { attacker_filter, defender_filter, amount } => format!("This turn your {} deals {amount} extra damage to an opposing {}.",render_board_filter(attacker_filter),render_board_filter(defender_filter)),
        Instr::ChooseMode {
            count,
            jump_targets,
            mode_conds,
        } => {
            let n = usize::from(count.min(3));
            let parts: Vec<String> = (0..n)
                .map(|i| match mode_conds[i] {
                    Some(cond) => format!("step {} (if {})", jump_targets[i], render_condition(cond)),
                    None => format!("step {}", jump_targets[i]),
                })
                .collect();
            format!("Choose a mode: {}.", parts.join(", or "))
        }
        Instr::DealActiveDamage { base } => {
            format!("Deal {base} damage to opponent's Active creature.")
        }
        Instr::BenchSnipeDamage { damage } => {
            format!("Deal {damage} damage to 1 of opponent's creatures.")
        }
        Instr::PlaceActiveCountersPerHand { counters_per_card } => format!(
            "Place {counters_per_card} {} on opponent's Active creature for each card in your hand.",
            plural(
                counters_per_card as usize,
                "damage counter",
                "damage counters"
            )
        ),
        Instr::DistributeBenchCounters { counters } => format!(
            "Place {counters} {} on opponent's Benched creatures in any way you like.",
            plural(counters as usize, "damage counter", "damage counters")
        ),
        Instr::MoveDamageCounters { max_counters } => format!(
            "Move up to {max_counters} {} from 1 of your creatures to 1 of opponent's creatures.",
            plural(max_counters as usize, "damage counter", "damage counters")
        ),
        Instr::PlaceCountersOnSelectedSlot { counters } => format!(
            "Place {counters} {} on the chosen creature.",
            plural(counters as usize, "damage counter", "damage counters")
        ),
        Instr::SwitchActive { seat } => match seat {
            RelSeat::Actor => {
                "Switch your Active creature with 1 of your Benched creatures.".to_string()
            }
            RelSeat::Opponent => {
                "Switch opponent's Active creature with 1 of opponent's Benched creatures."
                    .to_string()
            }
        },
        Instr::BounceOrShuffleHost { to_deck: false } => {
            "Return this creature and all attached cards to your hand.".to_string()
        }
        Instr::BounceOrShuffleHost { to_deck: true } => {
            "Shuffle this creature and all attached cards into your deck.".to_string()
        }
        Instr::EvolutionSkipBasicToStage2 => {
            "Evolve 1 of your Basic creatures directly into a matching Stage 2 creature from your hand."
                .to_string()
        }
        Instr::DiscardOppEnergy {
            special_only: false,
        } => "Discard 1 Energy from 1 of opponent's creatures.".to_string(),
        Instr::DiscardOppEnergy { special_only: true } => {
            "Discard 1 Special Energy from 1 of opponent's creatures.".to_string()
        }
        Instr::ApplyCondition { seat, cond } => {
            let cond_str = render_special_conditions(cond);
            format!(
                "{} Active creature is now {cond_str}.",
                capitalize(seat_possessive(seat))
            )
        }
        Instr::AddSeatLock { kind, turns_ahead } => match kind {
            EffectKind::ItemLock => format!(
                "Opponent cannot play Item cards (duration +{turns_ahead} {}).",
                plural(turns_ahead as usize, "turn", "turns")
            ),
            EffectKind::AceSpecLock => format!(
                "Opponent cannot play ACE SPEC cards (duration +{turns_ahead} {}).",
                plural(turns_ahead as usize, "turn", "turns")
            ),
            EffectKind::EvolveFromHandLock => format!(
                "Opponent cannot play creatures from hand to evolve (duration +{turns_ahead} {}).",
                plural(turns_ahead as usize, "turn", "turns")
            ),
            EffectKind::PoisonedCantRetreat => format!(
                "Opponent's Poisoned creatures cannot retreat (duration +{turns_ahead} {}).",
                plural(turns_ahead as usize, "turn", "turns")
            ),
            EffectKind::ExtraPrizeOnActiveKoIfTera => {
                "This turn, if opponent's Active creature is Knocked Out by damage from an attack by your creature with the bench damage shield trait, take 1 more Prize card.".to_string()
            }
            EffectKind::None => "Apply no seat lock.".to_string(),
            EffectKind::CantRetreat | EffectKind::CantAttack | EffectKind::TurnDamageBoost
            | EffectKind::CantUseAttackSlot | EffectKind::PreventDamageAndEffectsHost
            | EffectKind::ReduceDamageTakenHost | EffectKind::OutgoingDamagePenalty
            | EffectKind::PreventDamageFromBasic | EffectKind::PreventDamageFromEvolution
            | EffectKind::AttackHistory | EffectKind::AbilityHistory | EffectKind::NoWeakness
            | EffectKind::IncreaseDamageTaken | EffectKind::PreventDamageAndEffectsFromFilter
            | EffectKind::RetaliateCounters => "Invalid seat lock.".into(),
        },
        Instr::HealActive { amount } => {
            format!("Heal {amount} damage from your Active creature.")
        }
        Instr::BottomDeckPick {
            look,
            min,
            max,
            filter,
            rest_dest,
            reveal_public,
        } => {
            let rest = match rest_dest {
                TopDeckRest::Bottom => "put the rest on the bottom",
                TopDeckRest::Discard => "discard the rest",
                TopDeckRest::ShuffleIntoDeck => "shuffle the rest into the deck",
                TopDeckRest::ShuffleToBottom => "shuffle the rest and put them on the bottom",
            };
            let rev = if reveal_public { ", reveal it," } else { "" };
            format!("Look at the bottom {look} cards. Take {min} to {max} matching {}{rev} into hand and {rest}.", render_card_filter(filter))
        }
        Instr::DiscardTools {
            seat,
            both_players,
            min,
            max,
        } => {
            let scope = if both_players { "any creature in play".to_string() } else { format!("{} creatures", seat_possessive(seat)) };
            let count = if min == 0 { format!("up to {max}") } else { format!("{min} to {max}") };
            format!("Discard {count} Tools attached to {scope}.")
        }
        Instr::DiscardOwnBoardEnergy { max, basic_only } => format!(
            "Discard up to {max} {}Energy attached to your creatures.",
            if basic_only { "Basic " } else { "" }
        ),
        Instr::SwitchOwnMatchingBenchToActive { filter, poison_new_active } => format!(
            "Switch 1 of your Benched {} with your Active creature{}.",
            render_board_filter(filter),
            if poison_new_active { "; the new Active creature is now Poisoned" } else { "" }
        ),
        Instr::MoveOppDamageCounters { max_counters } => format!(
            "Move up to {max_counters} damage counters, 1 at a time, from 1 of your opponent's creatures to another of their creatures."
        ),
        Instr::HealSlotAndDiscardAttachedEnergy {
            seat,
            filter,
            return_to_hand,
        } => format!(
            "Heal all damage from 1 of {} {}, then {} all Energy attached to it.",
            seat_possessive(seat),
            render_board_filter(filter),
            if return_to_hand { "return to hand" } else { "discard" }
        ),
        Instr::DrawUntilHandSize { count } => {
            format!("Draw cards until you have {count} cards in your hand.")
        }
        Instr::HealBoard { seat, amount } => {
            format!("Heal {amount} damage from each of {} creatures.", seat_possessive(seat))
        }
        Instr::MoveHostEnergyToBench { basic_only } => format!(
            "Move 1 {}Energy from this creature to 1 of your Benched creatures.",
            if basic_only { "Basic " } else { "" }
        ),
        Instr::PlaceCountersOnEachOppSlot { counters } => {
            format!("Place {counters} damage counters on each of opponent's creatures.")
        }
        Instr::SelfAttackDamage { damage } => {
            format!("Deal {damage} damage to this creature.")
        }
        Instr::DealRawActiveDamage {
            base,
            ignore_defender_effects,
        } => format!(
            "Deal {base} damage to opponent's Active creature (ignoring Weakness and Resistance{}).",
            if ignore_defender_effects { " and defender effects" } else { "" }
        ),
        Instr::CopyOppActiveAttackIfTera => "Copy an attack from the opposing Active if it has the required trait.".into(),
        Instr::HealActivePerDiscardedCopy { base, per_copy } => format!("Heal your Active by {base} plus {per_copy} for each other discarded copy."),
        Instr::ReplacePrizesFromDeck => "Shuffle your Prize cards to the bottom of your deck and deal that many new Prize cards.".into(),
        Instr::EndTurnAfterEffect => "End the turn after resolving this effect.".into(),
        Instr::SearchAttachToChosenBoard { board_filter, energy, max_hosts, active_condition } => format!("Choose up to {max_hosts} allied {} before searching for a basic {energy:?} Energy per host. Shuffle, then apply condition {active_condition} if the Active received Energy.", render_board_filter(board_filter)),
        Instr::CopyBenchAttack { filter } => format!(
            "Choose 1 of your Benched {}'s attacks and use it as this attack.",
            render_board_filter(filter)
        ),
        Instr::MoveOwnEnergyToHost { switch_host_to_active } => format!(
            "{}Move any number of Energy from your other creatures to this creature.",
            if switch_host_to_active { "Switch this creature into the Active slot. " } else { "" }
        ),
        Instr::MoveHostEnergy { min, max, filter, to_hand, to_deck } => {
            let dest = if to_hand { "into your hand" } else if to_deck { "into your deck and shuffle" } else { "to discard" };
            if max == u8::MAX {
                format!("Move all {} from this creature {dest}.", render_card_filter(filter))
            } else {
                format!("Move {min} to {max} {} from this creature {dest}.", render_card_filter(filter))
            }
        }
        Instr::AttachToDistinctTargets {
            src,
            card_filter,
            board_filter,
            min_targets,
            max_targets,
            counters_on_attached,
            poison_if_active,
            heal_amount,
        } => {
            let mut extra = String::new();
            if counters_on_attached > 0 {
                extra.push_str(&format!(
                    " Place {counters_on_attached} {} on each creature attached to.",
                    plural(counters_on_attached as usize, "damage counter", "damage counters")
                ));
            }
            if poison_if_active {
                extra.push_str(" If attached to your Active creature, it is now Poisoned.");
            }
            if heal_amount > 0 {
                extra.push_str(&format!(
                    " Heal {heal_amount} damage from each creature attached to."
                ));
            }
            format!(
                "Attach {} from {} to {min_targets} to {max_targets} distinct {}.{}",
                render_card_filter(card_filter),
                seat_zone(RelSeat::Actor, src),
                render_board_filter(board_filter),
                extra
            )
        }
        Instr::DiscardTopAndRecover { count } => format!(
            "Move {count} cards from the top of your deck to the discard pile, then recover one from that group."
        ),
        Instr::DiscardTopDeck { seat, count } => format!(
            "Discard the top {count} {} of {} deck.",
            plural(count as usize, "card", "cards"),
            seat_possessive(seat)
        ),
        Instr::DiscardRandomHand { seat, count } => format!(
            "Discard {count} random {} from {} hand.",
            plural(count as usize, "card", "cards"),
            seat_possessive(seat)
        ),
        Instr::BenchSnipeFiltered { damage, filter, max_targets, ignore_wr_and_effects } => {
            let bypass = if ignore_wr_and_effects { " ignoring weakness, resistance, and defender effects" } else { "" };
            format!("Deal {damage} damage{bypass} to {max_targets} distinct opposing targets matching {}.", render_board_filter(filter))
        }
        Instr::AllocateOppDamage { damage_per_pick, picks } => format!("Allocate {picks} picks among opposing creatures. Deal {damage_per_pick} damage per pick without weakness or resistance."),
        Instr::DealActiveDamageOpts { base, apply_weakness, apply_resistance, ignore_defender_effects } => {
            let mut text = format!("Deal {base} damage to the opposing Active");
            if !apply_weakness { text.push_str(", ignoring weakness"); }
            if !apply_resistance { text.push_str(", ignoring resistance"); }
            if ignore_defender_effects { text.push_str(", ignoring defender effects"); }
            text.push('.');
            text
        }
        Instr::KoOppActive => "Knock out the opposing Active.".into(),
        Instr::SwitchActiveFiltered { seat, chooser, filter } => format!("{chooser:?} chooses a {} on {seat:?}'s Bench to switch with their Active.", render_board_filter(filter)),
        Instr::LockChosenOppAttackSlot => "Choose an attack of the opposing Active. It cannot use that attack during its next turn.".into(),
        Instr::MultiplyOppCounters { min_targets, max_targets, multiplier } => format!(
            "Choose {min_targets} to {max_targets} opposing creatures and multiply their damage counters by {multiplier}."
        ),
    };
    Some(text)
}

#[allow(clippy::too_many_arguments)]
fn render_pick_from_zone(
    zone_owner: RelSeat,
    src: PickZone,
    filter: CardFilter,
    min: u8,
    max: u8,
    distinct_elements: bool,
    dest: PickDest,
    reveal_public: bool,
) -> String {
    let verb = match src {
        PickZone::Deck => "Search",
        PickZone::Hand | PickZone::Discard => "Choose",
    };
    let count_phrase = if min == max {
        format!("{max}")
    } else if min == 0 {
        format!("up to {max}")
    } else {
        format!("{min} to {max}")
    };
    let filter_phrase = render_card_filter(filter);
    let distinct_clause = if distinct_elements {
        " of different elements"
    } else {
        ""
    };
    let pronoun = plural(max as usize, "it", "them");
    let reveal_clause = if reveal_public {
        format!(", reveal {pronoun},")
    } else {
        String::new()
    };
    let dest_clause = match dest {
        PickDest::AttachToMatchingActorSlots(filter) => format!(
            "and attach each to one of your matching creatures ({})",
            render_board_filter(filter)
        ),
        PickDest::AttachToChosenActorSlots => "and attach each to one of your creatures".into(),
        PickDest::ActorHand => format!("and put {pronoun} into your hand"),
        PickDest::ActorBench => format!("and put {pronoun} onto your Bench"),
        PickDest::ActorDeck => format!("and put {pronoun} into your deck"),
        PickDest::ActorDiscard => format!("and discard {pronoun}"),
        PickDest::ActorTopDeckOrdered if src == PickZone::Deck => {
            format!("then shuffle your deck and put {pronoun} on top of it in any order")
        }
        PickDest::ActorTopDeckOrdered => format!("and put {pronoun} on top of your deck in any order"),
        PickDest::RevealInHand => format!("and reveal {pronoun} in your hand"),
        PickDest::RevealInHandCountElements => {
            format!("and reveal {pronoun} together, counting each distinct element once")
        }
        PickDest::AttachAllToOneChosenSlot(_) => format!("and attach {pronoun} to one matching host"),
        PickDest::ActorBenchAnyStage => format!("and put {pronoun} onto your Bench at its printed stage"),
        PickDest::ZoneOwnerBench => format!("and put {pronoun} onto its owner's Bench"),
        PickDest::ZoneOwnerDeckBottom => format!("and put {pronoun} on the bottom of that player's deck"),
        PickDest::ZoneOwnerDiscard => format!("and discard {pronoun} from that player's zone"),
        PickDest::AttachToSelectedSlot => format!("and attach {pronoun} to the chosen creature"),
        PickDest::AttachToHost => format!("and attach {pronoun} to this creature"),
        PickDest::SwapSelectedSlotRoot => format!(
            "and switch {pronoun} with the chosen creature, keeping its attached cards, damage counters, Special Conditions, turns in play, and effects (discard the replaced creature)"
        ),
        PickDest::SplitHandAndAttach => {
            "put 1 into your hand and attach 1 to the chosen creature".to_string()
        }
    };

    match src {
        PickZone::Deck => format!(
            "{verb} {} for {count_phrase} {filter_phrase}{distinct_clause}{reveal_clause} {dest_clause}.",
            seat_zone(zone_owner, src)
        ),
        PickZone::Hand | PickZone::Discard => format!(
            "{verb} {count_phrase} {filter_phrase}{distinct_clause} from {}{reveal_clause} {dest_clause}.",
            seat_zone(zone_owner, src)
        ),
    }
}

fn render_special_conditions(mask: u8) -> String {
    let mut names = Vec::new();
    if (mask & COND_ASLEEP) != 0 {
        names.push("Asleep");
    }
    if (mask & COND_BURNED) != 0 {
        names.push("Burned");
    }
    if (mask & COND_CONFUSED) != 0 {
        names.push("Confused");
    }
    if (mask & COND_PARALYZED) != 0 {
        names.push("Paralyzed");
    }
    if (mask & COND_POISONED) != 0 {
        names.push("Poisoned");
    }
    if names.is_empty() {
        format!("affected by condition mask 0x{mask:02x}")
    } else {
        names.join(" and ")
    }
}

fn render_element(elem: Element) -> &'static str {
    match elem {
        Element::Colorless => "Colorless",
        Element::Grass => "Grass",
        Element::Fire => "Fire",
        Element::Water => "Water",
        Element::Lightning => "Lightning",
        Element::Psychic => "Psychic",
        Element::Fighting => "Fighting",
        Element::Darkness => "Darkness",
        Element::Metal => "Metal",
        Element::Dragon => "Dragon",
    }
}

fn render_stage(stage: Stage) -> &'static str {
    match stage {
        Stage::Basic => "Basic",
        Stage::Stage1 => "Stage 1",
        Stage::Stage2 => "Stage 2",
    }
}

fn seat_possessive(seat: RelSeat) -> &'static str {
    match seat {
        RelSeat::Actor => "your",
        RelSeat::Opponent => "opponent's",
    }
}

fn seat_has(seat: RelSeat) -> &'static str {
    match seat {
        RelSeat::Actor => "you have",
        RelSeat::Opponent => "opponent has",
    }
}

fn seat_zone(seat: RelSeat, zone: PickZone) -> String {
    let z = match zone {
        PickZone::Deck => "deck",
        PickZone::Hand => "hand",
        PickZone::Discard => "discard pile",
    };
    format!("{} {z}", seat_possessive(seat))
}

fn plural<'a>(n: usize, singular: &'a str, plural: &'a str) -> &'a str {
    if n == 1 { singular } else { plural }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}
