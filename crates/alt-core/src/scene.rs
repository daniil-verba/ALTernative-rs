use std::collections::HashMap;

use crate::components::{
    Children, Collider, Health, Name, Parent, Script, Sprite, Tag, Transform, Vec2, Velocity,
    Visibility,
};
use crate::entity::Entity;

/// A scene is a set of entities and their components.
///
/// The storage intentionally mirrors the original C++ engine: one hash map per
/// component type. Entities are addressed by index plus generation, so a stale
/// handle can never accidentally refer to a recycled entity.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub name: String,

    generations: Vec<u32>,
    free_indices: Vec<u32>,

    pub names: HashMap<Entity, Name>,
    pub transforms: HashMap<Entity, Transform>,
    pub parents: HashMap<Entity, Parent>,
    pub children: HashMap<Entity, Children>,
    pub sprites: HashMap<Entity, Sprite>,
    pub visibilities: HashMap<Entity, Visibility>,
    pub tags: HashMap<Entity, Tag>,
    pub healths: HashMap<Entity, Health>,
    pub velocities: HashMap<Entity, Velocity>,
    pub scripts: HashMap<Entity, Script>,
    pub colliders: HashMap<Entity, Collider>,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new("Untitled Scene")
    }
}

impl Scene {
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            generations: Vec::new(),
            free_indices: Vec::new(),
            names: HashMap::new(),
            transforms: HashMap::new(),
            parents: HashMap::new(),
            children: HashMap::new(),
            sprites: HashMap::new(),
            visibilities: HashMap::new(),
            tags: HashMap::new(),
            healths: HashMap::new(),
            velocities: HashMap::new(),
            scripts: HashMap::new(),
            colliders: HashMap::new(),
        }
    }

    /// Removes every entity and resets id generation. The scene name is kept.
    pub fn clear(&mut self) {
        self.names.clear();
        self.transforms.clear();
        self.parents.clear();
        self.children.clear();
        self.sprites.clear();
        self.visibilities.clear();
        self.tags.clear();
        self.healths.clear();
        self.velocities.clear();
        self.scripts.clear();
        self.colliders.clear();
        self.generations.clear();
        self.free_indices.clear();
    }

    /// Creates an entity with default transform, name and visibility.
    pub fn create_entity(&mut self) -> Entity {
        let entity = if let Some(index) = self.free_indices.pop() {
            let generation = self.generations[index as usize].wrapping_add(1);
            self.generations[index as usize] = generation;
            Entity::new(index, generation)
        } else {
            let index = self.generations.len() as u32;
            self.generations.push(0);
            Entity::new(index, 0)
        };

        self.transforms.insert(entity, Transform::default());
        self.names
            .insert(entity, Name(format!("Entity {}", entity.index)));
        self.visibilities.insert(entity, Visibility::default());
        entity
    }

    /// Checks that `entity` was created and has not been destroyed.
    #[must_use]
    pub fn is_valid(&self, entity: Entity) -> bool {
        if !entity.is_valid() || entity.index as usize >= self.generations.len() {
            return false;
        }
        self.generations[entity.index as usize] == entity.generation
            && !self.free_indices.contains(&entity.index)
    }

    /// Destroys a single entity. Its children are unparented, not destroyed.
    ///
    /// Returns `false` when the handle is invalid or stale.
    pub fn destroy_entity(&mut self, entity: Entity) -> bool {
        if !self.is_valid(entity) {
            return false;
        }

        if let Some(parent) = self.parents.remove(&entity) {
            if let Some(children) = self.children.get_mut(&parent.0) {
                children.0.retain(|child| *child != entity);
            }
        }

        if let Some(children) = self.children.remove(&entity) {
            for child in children.0 {
                if self
                    .parents
                    .get(&child)
                    .is_some_and(|parent| parent.0 == entity)
                {
                    self.parents.remove(&child);
                }
            }
        }

        self.names.remove(&entity);
        self.transforms.remove(&entity);
        self.sprites.remove(&entity);
        self.visibilities.remove(&entity);
        self.tags.remove(&entity);
        self.healths.remove(&entity);
        self.velocities.remove(&entity);
        self.scripts.remove(&entity);
        self.colliders.remove(&entity);

        if !self.free_indices.contains(&entity.index) {
            self.free_indices.push(entity.index);
        }
        true
    }

    /// Destroys the entity together with its whole subtree.
    pub fn destroy_entity_recursive(&mut self, entity: Entity) -> bool {
        if !self.is_valid(entity) {
            return false;
        }

        let mut stack = vec![entity];
        let mut subtree = Vec::new();
        while let Some(current) = stack.pop() {
            if !self.is_valid(current) {
                continue;
            }
            subtree.push(current);
            stack.extend(self.get_children(current));
        }

        for current in subtree {
            self.destroy_entity(current);
        }
        true
    }

    /// All live entities in ascending index order (stable UI order).
    #[must_use]
    pub fn entity_ids(&self) -> Vec<Entity> {
        self.generations
            .iter()
            .enumerate()
            .filter_map(|(index, &generation)| {
                let index = index as u32;
                if self.free_indices.contains(&index) {
                    None
                } else {
                    Some(Entity::new(index, generation))
                }
            })
            .collect()
    }

    /// Alias for [`Scene::entity_ids`].
    #[must_use]
    pub fn entities(&self) -> Vec<Entity> {
        self.entity_ids()
    }

    #[must_use]
    pub fn entity_count(&self) -> usize {
        self.generations
            .len()
            .saturating_sub(self.free_indices.len())
    }

    // ------------------------------------------------------------------
    // Transform
    // ------------------------------------------------------------------

    #[must_use]
    pub fn get_transform(&self, entity: Entity) -> Option<&Transform> {
        self.transforms.get(&entity)
    }

    pub fn insert_transform(&mut self, entity: Entity, transform: Transform) -> bool {
        if !self.is_valid(entity) {
            return false;
        }
        self.transforms.insert(entity, transform);
        true
    }

    pub fn set_position(&mut self, entity: Entity, position: Vec2) {
        if let Some(transform) = self.transforms.get_mut(&entity) {
            transform.position = position;
        }
    }

    #[must_use]
    pub fn get_position(&self, entity: Entity) -> Vec2 {
        self.transforms
            .get(&entity)
            .map(|transform| transform.position)
            .unwrap_or(Vec2::ZERO)
    }

    pub fn set_rotation(&mut self, entity: Entity, degrees: f32) {
        if let Some(transform) = self.transforms.get_mut(&entity) {
            transform.rotation = degrees;
        }
    }

    #[must_use]
    pub fn get_rotation(&self, entity: Entity) -> f32 {
        self.transforms
            .get(&entity)
            .map(|transform| transform.rotation)
            .unwrap_or(0.0)
    }

    pub fn set_scale(&mut self, entity: Entity, scale: Vec2) {
        if let Some(transform) = self.transforms.get_mut(&entity) {
            transform.scale = scale;
        }
    }

    #[must_use]
    pub fn get_scale(&self, entity: Entity) -> Vec2 {
        self.transforms
            .get(&entity)
            .map(|transform| transform.scale)
            .unwrap_or(Vec2::ONE)
    }

    /// World transform of an entity, composed from its parents.
    ///
    /// Returns `None` for an invalid handle or a malformed parent chain (for
    /// example a cycle created by hand-editing a scene file). A missing local
    /// transform is treated as the identity transform.
    #[must_use]
    pub fn world_transform(&self, entity: Entity) -> Option<Transform> {
        if !self.is_valid(entity) {
            return None;
        }

        let mut chain = Vec::new();
        let mut current = entity;
        let mut steps = 0usize;
        loop {
            chain.push(self.transforms.get(&current).copied().unwrap_or_default());

            let Some(parent) = self.get_parent(current) else {
                break;
            };
            if !self.is_valid(parent) {
                break;
            }
            current = parent;
            steps += 1;
            if steps > self.generations.len() {
                return None;
            }
        }

        let mut world = Transform::default();
        for local in chain.iter().rev() {
            world = Transform::compose(world, *local);
        }
        Some(world)
    }

    /// World-space position of an entity.
    #[must_use]
    pub fn world_position(&self, entity: Entity) -> Vec2 {
        self.world_transform(entity)
            .map(|transform| transform.position)
            .unwrap_or(Vec2::ZERO)
    }

    /// Moves an entity to a world-space position, converting it to the local
    /// position required by its parent.
    ///
    /// Returns `false` when the handle is invalid.
    pub fn set_world_position(&mut self, entity: Entity, position: Vec2) -> bool {
        if !self.is_valid(entity) {
            return false;
        }
        if !position.is_finite() {
            return false;
        }

        let local = match self.get_parent(entity) {
            Some(parent) if self.is_valid(parent) => self
                .world_transform(parent)
                .map(|transform| transform.inverse_transform_point(position))
                .unwrap_or(position),
            _ => position,
        };

        if let Some(transform) = self.transforms.get_mut(&entity) {
            transform.position = local;
            true
        } else {
            false
        }
    }

    // ------------------------------------------------------------------
    // Sprite
    // ------------------------------------------------------------------

    /// Assigns a texture path, creating a sprite component when needed.
    pub fn set_texture(&mut self, entity: Entity, path: impl Into<String>) -> bool {
        if !self.is_valid(entity) {
            return false;
        }
        self.sprites.entry(entity).or_default().texture_path = path.into();
        true
    }

    pub fn clear_texture(&mut self, entity: Entity) {
        if let Some(sprite) = self.sprites.get_mut(&entity) {
            sprite.texture_path.clear();
        }
    }

    #[must_use]
    pub fn get_sprite(&self, entity: Entity) -> Option<&Sprite> {
        self.sprites.get(&entity)
    }

    #[must_use]
    pub fn get_sprite_mut(&mut self, entity: Entity) -> Option<&mut Sprite> {
        self.sprites.get_mut(&entity)
    }

    #[must_use]
    pub fn sprite_count(&self) -> usize {
        self.sprites.len()
    }

    // ------------------------------------------------------------------
    // Velocity
    // ------------------------------------------------------------------

    pub fn set_velocity(&mut self, entity: Entity, velocity: Vec2) {
        if self.is_valid(entity) {
            self.velocities.entry(entity).or_default().velocity = velocity;
        }
    }

    #[must_use]
    pub fn get_velocity(&self, entity: Entity) -> Vec2 {
        self.velocities
            .get(&entity)
            .map(|velocity| velocity.velocity)
            .unwrap_or(Vec2::ZERO)
    }

    // ------------------------------------------------------------------
    // Hierarchy
    // ------------------------------------------------------------------

    /// Parents `child` to `parent`. Rejects invalid entities, self-parenting
    /// and cycles.
    pub fn set_parent(&mut self, child: Entity, parent: Entity) -> bool {
        if child == parent || !self.is_valid(child) || !self.is_valid(parent) {
            return false;
        }
        if self.is_ancestor_of(child, parent) {
            return false;
        }

        if let Some(old_parent) = self.parents.get(&child).map(|parent| parent.0) {
            if let Some(children) = self.children.get_mut(&old_parent) {
                children.0.retain(|candidate| *candidate != child);
            }
        }

        self.parents.insert(child, Parent(parent));
        let children = self.children.entry(parent).or_default();
        if !children.0.contains(&child) {
            children.0.push(child);
        }
        true
    }

    pub fn remove_parent(&mut self, child: Entity) {
        if let Some(parent) = self.parents.remove(&child) {
            if let Some(children) = self.children.get_mut(&parent.0) {
                children.0.retain(|candidate| *candidate != child);
            }
        }
    }

    #[must_use]
    pub fn get_parent(&self, entity: Entity) -> Option<Entity> {
        self.parents.get(&entity).map(|parent| parent.0)
    }

    #[must_use]
    pub fn get_children(&self, entity: Entity) -> Vec<Entity> {
        self.children
            .get(&entity)
            .map(|children| children.0.clone())
            .unwrap_or_default()
    }

    /// Root entities (no parent), in ascending index order.
    #[must_use]
    pub fn get_root_entities(&self) -> Vec<Entity> {
        self.entity_ids()
            .into_iter()
            .filter(|entity| !self.parents.contains_key(entity))
            .collect()
    }

    /// Returns `true` when `ancestor` is `entity` or one of its parents.
    #[must_use]
    pub fn is_ancestor_of(&self, ancestor: Entity, mut entity: Entity) -> bool {
        let mut steps = 0usize;
        while let Some(parent) = self.get_parent(entity) {
            if parent == ancestor {
                return true;
            }
            entity = parent;
            steps += 1;
            if steps > self.generations.len() {
                return false;
            }
        }
        entity == ancestor
    }

    // ------------------------------------------------------------------
    // Names
    // ------------------------------------------------------------------

    pub fn set_entity_name(&mut self, entity: Entity, name: impl Into<String>) -> bool {
        if !self.is_valid(entity) {
            return false;
        }
        self.names.insert(entity, Name(name.into()));
        true
    }

    #[must_use]
    pub fn get_entity_name(&self, entity: Entity) -> String {
        self.names
            .get(&entity)
            .map(|name| name.0.clone())
            .unwrap_or_else(|| format!("Entity {}", entity.index))
    }

    /// Creates a copy of an entity with all known components.
    pub fn duplicate_entity(&mut self, entity: Entity) -> Option<Entity> {
        if !self.is_valid(entity) {
            return None;
        }

        let transform = self.transforms.get(&entity).copied();
        let sprite = self.sprites.get(&entity).cloned();
        let visibility = self.visibilities.get(&entity).copied();
        let tag = self.tags.get(&entity).cloned();
        let health = self.healths.get(&entity).copied();
        let velocity = self.velocities.get(&entity).copied();
        let script = self.scripts.get(&entity).cloned();
        let collider = self.colliders.get(&entity).copied();
        let parent = self.get_parent(entity);
        let name = format!("{} (Copy)", self.get_entity_name(entity));

        let copy = self.create_entity();
        self.set_entity_name(copy, name);

        if let Some(mut transform) = transform {
            transform.position += Vec2::new(16.0, 16.0);
            self.transforms.insert(copy, transform);
        }
        if let Some(sprite) = sprite {
            self.sprites.insert(copy, sprite);
        }
        if let Some(visibility) = visibility {
            self.visibilities.insert(copy, visibility);
        }
        if let Some(tag) = tag {
            self.tags.insert(copy, tag);
        }
        if let Some(health) = health {
            self.healths.insert(copy, health);
        }
        if let Some(velocity) = velocity {
            self.velocities.insert(copy, velocity);
        }
        if let Some(script) = script {
            self.scripts.insert(copy, script);
        }
        if let Some(collider) = collider {
            self.colliders.insert(copy, collider);
        }
        if let Some(parent) = parent {
            self.set_parent(copy, parent);
        }

        Some(copy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::INVALID_ENTITY;

    #[test]
    fn create_and_destroy_entities() {
        let mut scene = Scene::new("Test");
        let a = scene.create_entity();
        let b = scene.create_entity();
        assert!(scene.is_valid(a));
        assert!(scene.is_valid(b));
        assert_eq!(scene.entity_count(), 2);
        assert_eq!(scene.entity_ids(), vec![a, b]);

        assert!(scene.destroy_entity(a));
        assert!(!scene.is_valid(a));
        assert!(scene.is_valid(b));
        assert_eq!(scene.entity_count(), 1);
    }

    #[test]
    fn recycled_indices_get_a_new_generation() {
        let mut scene = Scene::new("Test");
        let first = scene.create_entity();
        assert!(scene.destroy_entity(first));

        let second = scene.create_entity();
        assert_eq!(first.index, second.index);
        assert_ne!(first.generation, second.generation);
        assert!(!scene.is_valid(first));
        assert!(scene.is_valid(second));
        assert!(!scene.destroy_entity(first));
    }

    #[test]
    fn hierarchy_operations_reject_cycles() {
        let mut scene = Scene::new("Test");
        let parent = scene.create_entity();
        let child = scene.create_entity();
        let grandchild = scene.create_entity();

        assert!(scene.set_parent(child, parent));
        assert!(scene.set_parent(grandchild, child));
        assert_eq!(scene.get_parent(child), Some(parent));
        assert_eq!(scene.get_children(parent), vec![child]);
        assert!(scene.is_ancestor_of(parent, grandchild));
        assert!(scene.is_ancestor_of(parent, parent));

        assert!(!scene.set_parent(parent, grandchild));
        assert!(!scene.set_parent(parent, parent));
        assert!(!scene.set_parent(INVALID_ENTITY, parent));
        assert_eq!(scene.get_root_entities(), vec![parent]);
    }

    #[test]
    fn destroying_entity_orphans_children() {
        let mut scene = Scene::new("Test");
        let parent = scene.create_entity();
        let child = scene.create_entity();
        assert!(scene.set_parent(child, parent));

        assert!(scene.destroy_entity(parent));
        assert!(scene.is_valid(child));
        assert_eq!(scene.get_parent(child), None);
        assert_eq!(scene.get_root_entities(), vec![child]);
    }

    #[test]
    fn recursive_destroy_removes_subtree() {
        let mut scene = Scene::new("Test");
        let a = scene.create_entity();
        let b = scene.create_entity();
        let c = scene.create_entity();
        assert!(scene.set_parent(b, a));
        assert!(scene.set_parent(c, b));

        assert!(scene.destroy_entity_recursive(a));
        assert_eq!(scene.entity_count(), 0);
        assert!(scene.entity_ids().is_empty());
    }

    #[test]
    fn duplicate_copies_components() {
        let mut scene = Scene::new("Test");
        let entity = scene.create_entity();
        scene.set_position(entity, Vec2::new(10.0, 20.0));
        scene.set_texture(entity, "hero.png");
        scene.set_entity_name(entity, "Hero");
        scene.tags.insert(entity, Tag("Player".to_string()));
        scene.healths.insert(entity, Health::default());

        let copy = scene.duplicate_entity(entity).unwrap();
        assert_ne!(copy, entity);
        assert_eq!(scene.get_position(copy), Vec2::new(26.0, 36.0));
        assert_eq!(
            scene.get_sprite(copy).unwrap().texture_path,
            "hero.png".to_string()
        );
        assert_eq!(scene.get_entity_name(copy), "Hero (Copy)");
        assert_eq!(scene.tags.get(&copy).unwrap().0, "Player");
        assert!(scene.healths.contains_key(&copy));
    }

    #[test]
    fn entity_ids_are_stable_and_sorted() {
        let mut scene = Scene::new("Test");
        let a = scene.create_entity();
        let b = scene.create_entity();
        let c = scene.create_entity();
        scene.destroy_entity(b);
        let d = scene.create_entity();

        assert_eq!(scene.entity_ids(), vec![a, d, c]);
        assert_eq!(scene.entity_ids(), scene.entity_ids());
    }

    #[test]
    fn world_transform_composes_parent_chain() {
        let mut scene = Scene::new("Test");
        let parent = scene.create_entity();
        let child = scene.create_entity();
        scene.insert_transform(
            parent,
            Transform {
                position: Vec2::new(100.0, 50.0),
                rotation: 90.0,
                scale: Vec2::new(2.0, 2.0),
            },
        );
        scene.insert_transform(
            child,
            Transform {
                position: Vec2::new(10.0, 0.0),
                rotation: 45.0,
                scale: Vec2::new(0.5, 0.5),
            },
        );
        assert!(scene.set_parent(child, parent));

        let world = scene.world_transform(child).unwrap();
        assert!((world.position.x - 100.0).abs() < 0.001);
        assert!((world.position.y - 70.0).abs() < 0.001);
        assert!((world.rotation - 135.0).abs() < 0.001);
        assert_eq!(world.scale, Vec2::new(1.0, 1.0));
        assert_eq!(scene.world_position(child), world.position);
    }

    #[test]
    fn set_world_position_converts_to_parent_space() {
        let mut scene = Scene::new("Test");
        let parent = scene.create_entity();
        let child = scene.create_entity();
        scene.insert_transform(
            parent,
            Transform {
                position: Vec2::new(100.0, 50.0),
                rotation: 90.0,
                scale: Vec2::new(2.0, 2.0),
            },
        );
        assert!(scene.set_parent(child, parent));

        assert!(scene.set_world_position(child, Vec2::new(100.0, 70.0)));
        assert!((scene.get_position(child).x - 10.0).abs() < 0.001);
        assert!((scene.get_position(child).y - 0.0).abs() < 0.001);
        assert_eq!(scene.world_position(child), Vec2::new(100.0, 70.0));
    }

    #[test]
    fn world_transform_rejects_invalid_and_cyclic_parents() {
        let mut scene = Scene::new("Test");
        let a = scene.create_entity();
        let b = scene.create_entity();
        assert!(scene.world_transform(INVALID_ENTITY).is_none());

        // Bypass `set_parent` to simulate a corrupt file with a cycle.
        scene.parents.insert(a, Parent(b));
        scene.parents.insert(b, Parent(a));
        assert!(scene.world_transform(a).is_none());
    }
}
