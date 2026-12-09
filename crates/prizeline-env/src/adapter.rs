//! Action-index resolution between external policy columns and native
//! `prizeline-core` actions.
//!
//! `NativeDirect` exposes every legal `Action` as one option. `DittoCompat`
//! collapses all `Action::Retreat { bench_slot }` options in the main phase into a
//! single virtual retreat option; selecting it retreats immediately when exactly
//! one bench target is legal, otherwise opens an adapter-local
//! `PendingRetreatBench` sub-prompt whose options are the bench targets.
//! `Action::Done` is always surfaced as the trailing submit column.

use prizeline_core::{
    Action, ActionList, CardDefId, MAX_CARDS, MatchSpec, MatchState, Phase, PromptKind, StepOutcome,
};

/// Option-surface policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionAdapter {
    NativeDirect,
    DittoCompat,
}

/// Adapter-local prompt state carried alongside a `MatchState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AdapterState {
    #[default]
    Idle,
    /// Virtual retreat selected with >= 2 legal bench targets: choose the target.
    PendingRetreatBench,
}

/// One selectable policy column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdapterChoice {
    Native(Action),
    /// `DittoCompat` collapsed retreat.
    VirtualRetreat,
    /// `DittoCompat` flattened opponent energy removal (`slot`, `energy def_id`).
    DiscardOppHostEnergy { slot: u8, def_id: CardDefId },
}

/// Column map for one decision: `options` then (optionally) the submit column.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActionMap {
    pub options: Vec<AdapterChoice>,
    /// `Some(Action::Done)` when a submit/finish column is legal.
    pub submit: Option<Action>,
    /// True while the adapter sub-prompt (retreat bench choice) is open.
    pub retreat_sub_prompt: bool,
    /// True while `DittoCompat` flattened a 2-step opponent energy removal prompt
    /// into 1-step `(host_slot, attached_energy)` options.
    pub opp_energy_flat_prompt: bool,
}

impl ActionMap {
    #[inline]
    pub fn option_count(&self) -> usize {
        self.options.len()
    }

    #[inline]
    pub fn can_submit(&self) -> bool {
        self.submit.is_some()
    }

    /// `optionCount + canSubmit`.
    #[inline]
    pub fn visible_count(&self) -> usize {
        self.options.len() + usize::from(self.submit.is_some())
    }

    /// Empty the map, keeping its option capacity.
    fn reset(&mut self) {
        self.options.clear();
        self.submit = None;
        self.retreat_sub_prompt = false;
        self.opp_energy_flat_prompt = false;
    }

    /// Resolve a policy column (`0 <= idx < visible_count`).
    pub fn resolve(&self, idx: i32) -> Option<AdapterChoice> {
        let i = usize::try_from(idx).ok()?;
        if i < self.options.len() {
            Some(self.options[i])
        } else if i == self.options.len() {
            self.submit.map(AdapterChoice::Native)
        } else {
            None
        }
    }
}

/// Empty map with room for every legal action.
fn presized(legal: &ActionList) -> ActionMap {
    ActionMap {
        options: Vec::with_capacity(legal.as_slice().len()),
        ..ActionMap::default()
    }
}

impl ActionAdapter {
    /// Build the column map for the current decision from the canonical legal list.
    pub fn build_map(self, state: AdapterState, legal: &ActionList) -> ActionMap {
        let mut map = presized(legal);
        self.fill_map(state, legal, &mut map);
        map
    }

    /// `build_map` into `map`, reusing its option capacity.
    fn fill_map(self, state: AdapterState, legal: &ActionList, map: &mut ActionMap) {
        map.reset();
        if state == AdapterState::PendingRetreatBench {
            map.retreat_sub_prompt = true;
            map.options.extend(
                legal
                    .as_slice()
                    .iter()
                    .filter(|a| matches!(a, Action::Retreat { .. }))
                    .map(|&a| AdapterChoice::Native(a)),
            );
            return;
        }
        let mut retreat_pushed = false;
        for &a in legal.as_slice() {
            match a {
                Action::Done => map.submit = Some(a),
                Action::Retreat { .. } if self == ActionAdapter::DittoCompat => {
                    if !retreat_pushed {
                        map.options.push(AdapterChoice::VirtualRetreat);
                        retreat_pushed = true;
                    }
                }
                _ => map.options.push(AdapterChoice::Native(a)),
            }
        }
    }

    /// Build the column map using live match context so `DittoCompat` can flatten
    /// 2-step opponent attached-energy removal prompts into 1-step energy options.
    pub fn build_map_for_state(
        self,
        state: AdapterState,
        st: &MatchState,
        spec: &MatchSpec,
        legal: &ActionList,
    ) -> ActionMap {
        let mut map = presized(legal);
        self.fill_map_for_state(state, st, spec, legal, &mut map);
        map
    }

    /// `build_map_for_state` into `map`, reusing its option capacity.
    pub(crate) fn fill_map_for_state(
        self,
        state: AdapterState,
        st: &MatchState,
        spec: &MatchSpec,
        legal: &ActionList,
        map: &mut ActionMap,
    ) {
        map.reset();
        if self == ActionAdapter::DittoCompat
            && state == AdapterState::Idle
            && let Some(special_only) = st.opp_energy_discard_host_special_only(spec)
        {
            map.opp_energy_flat_prompt = true;
            let mut defs = [CardDefId(0); MAX_CARDS];
            for &a in legal.as_slice() {
                match a {
                    Action::ChooseSlot { slot } => {
                        let n = st.distinct_attached_energy_defs_on_slot(
                            spec,
                            usize::from(slot),
                            special_only,
                            &mut defs,
                        );
                        for &def_id in &defs[..n] {
                            map.options
                                .push(AdapterChoice::DiscardOppHostEnergy { slot, def_id });
                        }
                    }
                    Action::Done => map.submit = Some(a),
                    _ => map.options.push(AdapterChoice::Native(a)),
                }
            }
            if !map.options.is_empty() {
                return;
            }
        }
        self.fill_map(state, legal, map);
    }

    /// Apply a resolved choice. Returns `None` when the choice only opened the
    /// adapter sub-prompt (no engine transition), else the engine step outcome.
    /// `choice` must come from `build_map` / `build_map_for_state` on this exact state.
    pub fn apply(
        self,
        adapter_state: &mut AdapterState,
        st: &mut MatchState,
        spec: &MatchSpec,
        choice: AdapterChoice,
    ) -> Option<StepOutcome> {
        match choice {
            AdapterChoice::Native(action) => {
                *adapter_state = AdapterState::Idle;
                Some(st.apply_verified_action(spec, action))
            }
            AdapterChoice::DiscardOppHostEnergy { slot, def_id } => {
                *adapter_state = AdapterState::Idle;
                let out = st.apply_verified_action(spec, Action::ChooseSlot { slot });
                if matches!(out, StepOutcome::Decision { .. })
                    && st.phase() == Phase::AwaitPrompt
                    && (st.is_opp_energy_discard_card_prompt(spec)
                        || st.prompt_kind() == PromptKind::ChooseOpponentEnergyCard)
                {
                    Some(st.apply_verified_action(spec, Action::ChooseCardDef { def_id }))
                } else {
                    Some(out)
                }
            }
            AdapterChoice::VirtualRetreat => {
                debug_assert_eq!(st.phase(), Phase::Main);
                let legal = st.legal_actions(spec);
                let mut targets = legal
                    .as_slice()
                    .iter()
                    .copied()
                    .filter(|a| matches!(a, Action::Retreat { .. }));
                let first = targets.next().expect("virtual retreat requires a target");
                if targets.next().is_none() {
                    *adapter_state = AdapterState::Idle;
                    Some(st.apply_verified_action(spec, first))
                } else {
                    *adapter_state = AdapterState::PendingRetreatBench;
                    None
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prizeline_core::CardDefId;

    fn list(actions: &[Action]) -> ActionList {
        let mut l = ActionList::new();
        for &a in actions {
            l.push(a);
        }
        l.canonicalize();
        l
    }

    #[test]
    fn ditto_compat_collapses_retreats_and_trails_submit() {
        let legal = list(&[
            Action::PlayTrainer { def_id: CardDefId(3) },
            Action::Retreat { bench_slot: 1 },
            Action::Retreat { bench_slot: 2 },
            Action::EndTurn,
        ]);
        let native = ActionAdapter::NativeDirect.build_map(AdapterState::Idle, &legal);
        assert_eq!(native.visible_count(), 4);
        let compat = ActionAdapter::DittoCompat.build_map(AdapterState::Idle, &legal);
        assert_eq!(compat.visible_count(), 3);
        assert_eq!(
            compat
                .options
                .iter()
                .filter(|c| **c == AdapterChoice::VirtualRetreat)
                .count(),
            1
        );
        let sub = ActionAdapter::DittoCompat.build_map(AdapterState::PendingRetreatBench, &legal);
        assert_eq!(sub.options.len(), 2);
        assert!(sub.retreat_sub_prompt && !sub.can_submit());

        let with_done = list(&[Action::Done, Action::ChooseCardDef { def_id: CardDefId(1) }]);
        let m = ActionAdapter::DittoCompat.build_map(AdapterState::Idle, &with_done);
        assert_eq!(m.option_count(), 1);
        assert!(m.can_submit());
        assert_eq!(m.resolve(1), Some(AdapterChoice::Native(Action::Done)));
        assert_eq!(m.resolve(2), None);
        assert_eq!(m.resolve(-1), None);
    }
}
