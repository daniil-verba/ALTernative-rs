//! Undo/redo history for scene edits.
//!
//! The editor stores full scene snapshots. Scenes are small, and snapshots
//! keep undo/redo reliable for every component without duplicating mutation
//! logic. Continuous gestures (dragging an entity, scrubbing a value, typing)
//! share an [`EditKey`] and coalesce into one undo step.

use alt_core::entity::Entity;
use alt_core::Scene;
use std::time::{Duration, Instant};

/// Maximum number of undo steps kept in memory.
const MAX_HISTORY: usize = 128;
const COALESCE_WINDOW: Duration = Duration::from_millis(700);

/// Editor state captured by the history.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub scene: Scene,
    pub selected: Entity,
}

/// Identifies a continuous edit gesture that should produce one undo step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EditKey {
    pub entity: Entity,
    pub field: &'static str,
}

impl EditKey {
    #[must_use]
    pub const fn new(entity: Entity, field: &'static str) -> Self {
        Self { entity, field }
    }
}

/// Undo/redo stack of scene snapshots.
///
/// `states` always contains the current state at `cursor`; earlier entries are
/// undo steps and later entries are redo steps.
pub struct History {
    states: Vec<Snapshot>,
    cursor: usize,
    last_key: Option<EditKey>,
    last_time: Option<Instant>,
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

impl History {
    #[must_use]
    pub fn new() -> Self {
        Self {
            states: Vec::new(),
            cursor: 0,
            last_key: None,
            last_time: None,
        }
    }

    /// Resets history to a single initial state, for example after loading or
    /// creating a scene.
    pub fn reset(&mut self, scene: &Scene, selected: Entity) {
        self.states = vec![Snapshot {
            scene: scene.clone(),
            selected,
        }];
        self.cursor = 0;
        self.end_group();
    }

    #[must_use]
    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }

    #[must_use]
    pub fn can_redo(&self) -> bool {
        self.cursor + 1 < self.states.len()
    }

    /// Records the current state after a discrete edit.
    ///
    /// Returns `true` when a new history entry was stored. Identical states
    /// are ignored so no-op operations do not create undo steps.
    pub fn commit(&mut self, scene: &Scene, selected: Entity) -> bool {
        if self.states.is_empty() {
            self.states.push(Snapshot {
                scene: scene.clone(),
                selected,
            });
            self.cursor = 0;
            self.end_group();
            return true;
        }

        if &self.states[self.cursor].scene == scene {
            self.end_group();
            return false;
        }

        self.states.truncate(self.cursor + 1);
        self.states.push(Snapshot {
            scene: scene.clone(),
            selected,
        });
        if self.states.len() > MAX_HISTORY + 1 {
            self.states.remove(0);
        }
        self.cursor = self.states.len() - 1;
        self.end_group();
        true
    }

    /// Records the current state after a continuous edit gesture.
    ///
    /// Consecutive calls with the same key within [`COALESCE_WINDOW`] replace
    /// the current undo step instead of pushing a new one, so a drag or typing
    /// session is undone as a single action.
    pub fn commit_grouped(
        &mut self,
        key: EditKey,
        scene: &Scene,
        selected: Entity,
        now: Instant,
    ) -> bool {
        let continues = self.last_key == Some(key)
            && self
                .last_time
                .is_some_and(|time| now.saturating_duration_since(time) <= COALESCE_WINDOW);

        if continues && !self.states.is_empty() {
            if &self.states[self.cursor].scene == scene {
                self.last_time = Some(now);
                return false;
            }
            self.states[self.cursor] = Snapshot {
                scene: scene.clone(),
                selected,
            };
            self.last_time = Some(now);
            return true;
        }

        if self
            .states
            .get(self.cursor)
            .is_some_and(|state| &state.scene == scene)
        {
            return false;
        }

        self.commit(scene, selected);
        self.last_key = Some(key);
        self.last_time = Some(now);
        true
    }

    /// Ends the current continuous gesture so the next edit starts a new step.
    pub fn end_group(&mut self) {
        self.last_key = None;
        self.last_time = None;
    }

    /// Restores the previous state.
    pub fn undo(&mut self) -> Option<Snapshot> {
        if self.cursor == 0 || self.states.is_empty() {
            return None;
        }
        self.cursor -= 1;
        self.end_group();
        Some(self.states[self.cursor].clone())
    }

    /// Reapplies the next state.
    pub fn redo(&mut self) -> Option<Snapshot> {
        if self.cursor + 1 >= self.states.len() {
            return None;
        }
        self.cursor += 1;
        self.end_group();
        Some(self.states[self.cursor].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_scene() -> (Scene, Entity) {
        let mut scene = Scene::new("Test");
        let entity = scene.create_entity();
        scene.set_entity_name(entity, "Before");
        (scene, entity)
    }

    #[test]
    fn undo_and_redo_restore_scene_and_selection() {
        let (mut scene, entity) = test_scene();
        let mut history = History::new();
        history.reset(&scene, entity);
        assert!(!history.can_undo());
        assert!(!history.can_redo());

        scene.set_entity_name(entity, "After");
        assert!(history.commit(&scene, entity));
        assert!(history.can_undo());

        let previous = history.undo().expect("undo snapshot");
        assert_eq!(previous.scene.get_entity_name(entity), "Before");
        assert_eq!(previous.selected, entity);
        assert!(history.can_redo());

        let next = history.redo().expect("redo snapshot");
        assert_eq!(next.scene.get_entity_name(entity), "After");
        assert!(history.can_undo());
    }

    #[test]
    fn grouped_edits_coalesce_into_one_step() {
        let (mut scene, entity) = test_scene();
        let initial = scene.clone();
        let mut history = History::new();
        history.reset(&scene, entity);
        let now = Instant::now();
        let key = EditKey::new(entity, "name");

        scene.set_entity_name(entity, "One");
        assert!(history.commit_grouped(key, &scene, entity, now));
        scene.set_entity_name(entity, "Two");
        assert!(history.commit_grouped(key, &scene, entity, now + Duration::from_millis(100)));

        let previous = history.undo().expect("undo snapshot");
        assert_eq!(previous.scene, initial);
        assert!(!history.can_undo());
    }

    #[test]
    fn grouped_edits_split_after_window_or_end_group() {
        let (mut scene, entity) = test_scene();
        let initial = scene.clone();
        let mut history = History::new();
        history.reset(&scene, entity);
        let now = Instant::now();
        let key = EditKey::new(entity, "name");

        scene.set_entity_name(entity, "One");
        history.commit_grouped(key, &scene, entity, now);
        scene.set_entity_name(entity, "Two");
        history.commit_grouped(key, &scene, entity, now + Duration::from_secs(2));

        let first_undo = history.undo().expect("first undo");
        assert_eq!(first_undo.scene.get_entity_name(entity), "One");
        assert_ne!(first_undo.scene, initial);

        let second_undo = history.undo().expect("second undo");
        assert_eq!(second_undo.scene, initial);

        scene = second_undo.scene;
        scene.set_entity_name(entity, "A");
        history.commit_grouped(key, &scene, entity, now);
        scene.set_entity_name(entity, "B");
        history.end_group();
        history.commit_grouped(key, &scene, entity, now + Duration::from_millis(10));

        let undo = history.undo().expect("undo after end group");
        assert_eq!(undo.scene.get_entity_name(entity), "A");
    }

    #[test]
    fn undo_restores_entity_creation_and_deletion() {
        use alt_core::entity::INVALID_ENTITY;

        let (mut scene, entity) = test_scene();
        let mut history = History::new();
        history.reset(&scene, entity);

        let created = scene.create_entity();
        history.commit(&scene, created);
        let after_create = history.undo().expect("undo create");
        assert!(!after_create.scene.is_valid(created));
        assert_eq!(after_create.selected, entity);

        let redone = history.redo().expect("redo create");
        assert!(redone.scene.is_valid(created));
        assert_eq!(redone.selected, created);

        scene = redone.scene;
        scene.destroy_entity_recursive(entity);
        history.commit(&scene, INVALID_ENTITY);
        let restore = history.undo().expect("undo delete");
        assert!(restore.scene.is_valid(entity));
        assert_eq!(restore.selected, created);
    }

    #[test]
    fn new_edit_clears_redo_stack() {
        let (mut scene, entity) = test_scene();
        let mut history = History::new();
        history.reset(&scene, entity);
        scene.set_entity_name(entity, "After");
        history.commit(&scene, entity);
        let previous = history.undo().expect("undo snapshot");
        assert!(history.can_redo());

        scene = previous.scene;
        scene.set_entity_name(entity, "Branch");
        history.commit(&scene, entity);
        assert!(!history.can_redo());
    }

    #[test]
    fn identical_state_is_not_recorded() {
        let (scene, entity) = test_scene();
        let mut history = History::new();
        history.reset(&scene, entity);
        assert!(!history.commit(&scene, entity));
        assert!(!history.can_undo());
    }

    #[test]
    fn reset_clears_history_and_seeds_new_state() {
        let (mut scene, entity) = test_scene();
        let mut history = History::new();
        history.reset(&scene, entity);
        scene.set_entity_name(entity, "After");
        history.commit(&scene, entity);
        history.undo();
        history.reset(&scene, entity);
        assert!(!history.can_undo());
        assert!(!history.can_redo());
    }

    #[test]
    fn history_respects_limit() {
        let (mut scene, entity) = test_scene();
        let mut history = History::new();
        history.reset(&scene, entity);
        for step in 0..(MAX_HISTORY + 10) {
            scene.set_entity_name(entity, format!("Step {step}"));
            history.commit(&scene, entity);
        }
        let mut count = 0;
        while history.undo().is_some() {
            count += 1;
        }
        assert_eq!(count, MAX_HISTORY);
    }
}
