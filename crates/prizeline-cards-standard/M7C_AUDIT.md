# M7c rule and implementation audit

The baseline is `041bc99fb5b60313c2e2d6f36220ac5927ce365a`, which contains M7b and M7a-v11. This inventory covers the VM changes. Card registration and pre-evolution catalog counts belong to the card shards.

## gap-spec errata against the baseline

| spec item | result |
|---|---|
| 0.1.1 | M7b recorded Supporter use. Factory also needs the trait of the Supporter actually played from hand. C3 records it until turn end. |
| 0.1.2 | Discarding down to an absolute size could discard the wrong number. Z6 makes the designated player choose exactly the relative count, clamped to the available hand. |
| 0.1.3 | Existing `HandSizeBelow(1)` excludes the Trainer being played. F1 supplies the missing non-Rule-Box attacker predicate. |
| 0.1.4 | M7b already has `OwnActiveHasAbilityWithTrait` and resolves suppression. F1 generalizes that test to other slots and combinations. |
| 0.1.5 | M7b supports an Active defender filter. Kieran applies to ex or V, Black Belt's Training to ex. Use an Active predicate with the appropriate printed traits. [Kieran](https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv06/154/) and [Black Belt's Training](https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv09/143/). |
| 0.1.6 | M7b already supports scaled damage with independent Weakness and Resistance options. |
| 0.1.7 | M7b already has `HostAttackModifiersForTrait` for the composite Tool. P0 adds separately gated passives. |
| 0.1.8 | M7b already has `SearchAndEvolveHostFromDeck`. Z9 extends selection to a filtered host, filtered evolution and optional second stage. |
| 0.1.9 | M7b already has the element-specific Energy provisions and `ReturnAfterHostAttackDiscard`, including the incarnation check. R6 uses this provision. |
| 0.1.10 | WHT-44 is registered. The stale shard comment has no VM consequence. |
| 0.1.11 | M7b's pair search seals two categories. Three separate searches would reveal earlier picks. Opcode 83 seals three optional picks and shuffles once. |
| 3.9 | M7b already uses a 128-bit opcode mask. The new opcodes retain all existing numeric IDs. Data storage follows the landed slot and pile layout. |

## public rulings and authoring decisions

| printing or timing window | decision and ruling reference |
|---|---|
| Dwebble, Ascension | An otherwise legal attack can evolve its host on the turn it entered play or on its controller's first turn. The ordinary restriction on attacking when going first still applies. [Official advanced rulebook, C-12](https://asia.pokemon-card.com/sg/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=32) and [PUI Rules Team, June 17, 2004, Ascension](https://doczz.net/doc/193314/rulings-compendium-lvx---pokemon-rulings-compendium). |
| Sylveon ex, Angelite | With one opposing Benched creature, return that one and its attached cards. With two or more, choose two. Shiftry's conditional instruction requires selecting three to keep before returning the remainder. [Official advanced rulebook, D-04 and E-20](https://asia.pokemon-card.com/sg/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf) and [Sylveon ex](https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv08/86/). |
| Magearna, Auto Heal | A manual or effect-driven attachment from hand supplies the same event. Finish the originating action, then resolve the listeners on the recipient. For simultaneous triggers the turn player chooses the order. [Official advanced rulebook, E-07](https://asia.pokemon-card.com/sg/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf) and [Professor Program update](https://professorprogram.pokemon.com/news/11473085). |
| Gengar ex, Fainting Spell | Resolve the attack-damage knockout trigger while the attacker is identifiable. The coin flip is mandatory. A successful retaliation joins the knockout group. Resolve prizes after removal, evaluate victory, then request any promotions. After an attack the player taking the next turn promotes first. [Printed card](https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/30th/154), [Fainting Spell rulings](https://compendium.pokegym.net/category/2-abilities/fainting-spell/) and [official advanced rulebook, I-D](https://asia.pokemon-card.com/sg/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=12). |
| Powerglass | The turn player orders end-of-turn effects, including an attached Energy's end-of-turn discard. Evaluate each effect when it resolves, before Checkup. The discard can change the cards available to a later effect. [Official advanced rulebook, E-21](https://asia.pokemon-card.com/sg/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=62). |
| Tyme | The printing announces the name, asks for an HP guess and reveals the chosen printing afterward. The owner-approved finite action domain contains the distinct positive printed HP values in the entire public catalog and one representative guaranteed miss, `0`. The menu does not depend on either physical decklist or on which printings of the announced species a player holds. [Printed card](https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv08/190/). |
| Eevee ex, Rainbow DNA | The evolution must come from hand and satisfy the printed ex restriction. The alias takes a card predicate. [Printed card](https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv8pt5/75/). |
| Accompanying Flute | Reveal only the specified top slice publicly. The acting player chooses eligible cards for the deck owner's Bench. Return the rest and shuffle. [Printed card](https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv06/142/). |

TEF-154, SSP-162 and SCR-142 are ACE SPEC. TWM-106 is Fighting, TWM-61 Giga Impact costs one Water, and DRI-154's attack costs three Colorless. [Maximum Belt](https://www.pokemon.com/uk/news/farigiraf-ex-maximum-belt-and-more-from-pokemon-tcg-scarlet-violet-temporal-forces), [Amulet of Hope](https://www.pokemon-card.com/card-search/details.php/card/46438), [Sparkling Crystal](https://www.pokemon-card.com/deck/confirm.html/deckID/EyySyy-cBH9Ob-yUMySp/), [Greninja ex](https://www.pokemon-card.com/card-search/details.php/card/45621), [Palafin ex](https://www.pokemon-card.com/card-search/details.php/card/45727), [Team Rocket's Porygon2](https://www.pokemon-card.com/card-search/details.php/card/47475).

## opcode and DSL inventory

| ID | instruction | program builder |
|---:|---|---|
| 83 | `SearchDeckTripleToHand` | `search_deck_triple_to_hand` |
| 84 | `DiscardHandExactly` | `discard_hand_exactly` |
| 85 | `DiscardTopDeckCountMatching` | `discard_top_deck_count_matching` |
| 86 | `DrawUntilBoardCount` | `draw_until_board_count` |
| 87 | `GuessHiddenStat` | `guess_hidden_stat` |
| 88 | `SwapHostWithDeckCard` | `swap_host_with_deck_card` |
| 89 | `ActOnAttacker` | `act_on_attacker` |
| 90 | `SlotOp` | `slot_op` |
| 91 | `BounceSlots` | `bounce_slots` |
| 92 | `SearchEvolution` | `search_evolution` |
| 93 | `MoveEnergyBetween` | `move_energy_between` |
| 94 | `TargetedHits` | `targeted_hits` |
| 95 | `ApplySlotLock` | `apply_slot_lock` |
| 96 | `CopyOppAttack` | `copy_opp_attack` |
| 97 | `CopyLastDiscardedAttack` | `copy_last_discarded_attack` |
| 98 | `RevealTopToBench` | `reveal_top_to_bench` |
| 99 | `DrawUntilScaledHandSize` | `draw_until_scaled_hand_size` |

## remaining primitive inventory

| gap | public implementation |
|---|---|
| F1, F2 | `BoardFilter::Pred`, `CardFilter::Pred`, `Predicates::{slot,card}`, `SlotPred`, `CardPred`, `Position`, `MatchSpec::with_predicates`, `ProgramBuilder::build_with_predicates`, `verify_program_with_predicates`. Admission checks predicate IDs and destination compatibility. |
| C1-C5 | `ActiveMatches`, `HostMatches`, `HostRemainingHpAtMost`, `HandSize` with `Comparison::{Lt,Eq,Gt}`, `HandSizesEqual`, `SupporterPlayedThisTurn`, `HostMovedToActiveThisTurn`, `AttackUsedLastOwnTurn`, `AttackUnusedLastOwnTurn`. Attack history keys on printed definition and attack slot. |
| S1-S4 | Reuse `HandSize(RelSeat)`; add `BoardEnergy` and `OppActiveRetreatCost`. Opcode 85 counts matching cards actually discarded. |
| T1-T3, A1, L1 | `TargetedHits`, `HitKind::{Damage,Counters}`, `SlotTarget::{Host,Selected,OppActive,TriggerSubject}`, `SlotAction::{Heal,ClearConditions,DiscardTool,DiscardEnergy}`, `AttackerAction::{KnockOut,PlaceCounters,ApplyCondition}`. New locks are `NoWeakness`, `IncreaseDamageTaken`, `PreventDamageAndEffectsFromFilter`. `AttackHistory` is a seat-wide lasting effect. |
| R1-R6 | Add `OnHostKnockedOutByOppAttack`, `OnOwnerEndOfTurn`, `OnMoveActiveToBench`, `OnOwnerAttachEnergyFromHand`. Extend `OnActiveDamagedByOppAttack` to live creature roots. Reuse the M7b returning-Energy provision for R6. |
| Z1-Z9 | New destinations are `ZoneOwnerBench`, `ActorBenchAnyStage`, `RevealInHand` and `AttachAllToOneChosenSlot`. Reuse `ZoneOwnerDeckBottom`. Additional DSL helpers are `reveal_in_hand` and `attach_all_to_one_chosen_slot`. Opcodes 84, 86, 92, 93, 98 and 99 cover the remaining movement, evolution and draw variants. |
| P0-P4 | `GatedPassive`, `CardDraft::gated_passive`, `CardDraft::passive2`, `CardDef::passives`, `AttackCostModifier`, `CostScope`, `AttackCostOverride`, `ReducePrizeTakenForFilter`, `MaxHpModifierStadium`. |
| P5-P10 | `PreventBenchDamageAndEffectsToSelf`, `IncreaseOppActiveRetreatWhileInPlay`, `CanUseOwnBenchAttacks`, `EvolveIgnoringTimingWhileActive`, `evolution_alias`, `RequireRelativeBoardCountToAttack`. |
| D1, K1-K3, X1-X2 | `CoinFlipPreventAttackDamage`, `CoinFlipSurviveKo`, `usable_turn_one_going_first`, `setup_place_active`, `enter_only_via_effect` and opcodes 87, 88, 96, 97. New chance nodes are `SetupRedraw`, `DamagePreventCoin`, `KoSurviveCoin` and `TargetHitCoin`. New public actions are `Mulligan`, `GuessHp`, `ResolveEndEffect`, and `ResolveTrigger`. |

## state and visibility

The current player's Supporter trait mask uses four pile flag bytes. In-play bit 5 records movement to Active and bit 6 marks a queued knockout trigger. The former reserved word stores the lethal attacker's incarnation. The former slot-position byte stores the prize reduction captured at lethal damage. The slot's array index already identifies its position. Existing flags retain their M7b meanings.

The VM stores sealed picks in a continuation frame. Each category has one private decision whether a search succeeds or fails. The public reveal occurs after the last decision. Opponent determinizations resample sealed choices and respect the species announcement during an HP guess. Simultaneous triggers use the high bit of the existing queue entry's seat byte to delimit a timing window. Continuing the game clears each window as it resolves. The settled snapshot exposes turn history, movement and lasting effects. The additive C entry point `prizeline_search_begin_live_main_with_turn_history` accepts the public Supporter mask.
