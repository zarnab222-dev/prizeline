//! Action-index resolution between external policy columns and native
//! `prizeline-core` actions.
//!
//! `NativeDirect` exposes every legal `Action` as one option. `DittoCompat`
//! collapses all `Action::Retreat { bench_slot }` options in the main phase into a
//! single virtual retreat option; selecting it retreats immediately when exactly
//! one bench target is legal, otherwise opens an adapter-local
//! `PendingRetreatBench` sub-prompt whose options are the bench targets.
//! `Action::Done` is always surfaced as the trailing submit column.

use prizeline_core::{Action, ActionList, MatchSpec, MatchState, Phase, StepOutcome};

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
}

/// Column map for one decision: `options` then (optionally) the submit column.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActionMap {
    pub options: Vec<AdapterChoice>,
    /// `Some(Action::Done)` when a submit/finish column is legal.
    pub submit: Option<Action>,
    /// True while the adapter sub-prompt (retreat bench choice) is open.
    pub retreat_sub_prompt: bool,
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

impl ActionAdapter {
    /// Build the column map for the current decision from the canonical legal list.
    pub fn build_map(self, state: AdapterState, legal: &ActionList) -> ActionMap {
        let mut map = ActionMap::default();
        if state == AdapterState::PendingRetreatBench {
            map.retreat_sub_prompt = true;
            map.options.extend(
                legal
                    .as_slice()
                    .iter()
                    .filter(|a| matches!(a, Action::Retreat { .. }))
                    .map(|&a| AdapterChoice::Native(a)),
            );
            return map;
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
        map
    }

    /// Apply a resolved choice. Returns `None` when the choice only opened the
    /// adapter sub-prompt (no engine transition), else the engine step outcome.
    /// `choice` must come from `build_map` on this exact state.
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
