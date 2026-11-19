use crate::components::*;
use crate::entity::{Entity, INVALID_ENTITY};
use std::collections::HashMap;

/// A scene is a set of entities and their components.
///
/// The storage intentionally mirrors the original C++ engine: one hash map per
/// component type. It keeps the port small, predictable and easy to inspect in
/// the editor.
#[derive(Clone, Debug)]
pub struct Scene {
    pub scene_name: String,

    pub transforms: HashMap<Entity, TransformComponent>,
    pub sprites: HashMap<Entity, SpriteComponent>,
    pub velocities: HashMap<Entity, VelocityComponent>,
    pub tags: HashMap<Entity, TagComponent>,
    pub healths: HashMap<Entity, HealthComponent>,
    pub colliders: HashMap<Entity, ColliderComponent>,
    pub scripts: HashMap<Entity, ScriptComponent>,

    pub names: HashMap<Entity, NameComponent>,
    pub parents: HashMap<Entity, ParentComponent>,
    pub children: HashMap<Entity, ChildrenComponent>,
    pub visibility: HashMap<Entity, VisibilityComponent>,

    next_entity: Entity,
    free_entities: Vec<Entity>,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Self {
        Self {
            scene_name: "Untitled Scene".to_string(),
            transforms: HashMap::new(),
            sprites: HashMap::new(),
            velocities: HashMap::new(),
            tags: HashMap::new(),
            healths: HashMap::new(),
            colliders: HashMap::new(),
            scripts: HashMap::new(),
            names: HashMap::new(),
            parents: HashMap::new(),
            children: HashMap::new(),
            visibility: HashMap::new(),
            next_entity: 0,
            free_entities: Vec::new(),
        }
    }

    /// Removes every entity and resets id generation.
    pub fn clear(&mut self) {
        self.scene_name = "Untitled Scene".to_string();
        self.transforms.clear();
        self.sprites.clear();
        self.velocities.clear();
        self.tags.clear();
        self.healths.clear();
        self.colliders.clear();
        self.scripts.clear();
        self.names.clear();
        self.parents.clear();
        self.children.clear();
        self.visibility.clear();
        self.next_entity = 0;
        self.free_entities.clear();
    }

    pub fn entity_count(&self) -> usize {
        self.transforms.len()
    }

    pub fn create_entity(&mut self) -> Entity {
        let entity = self.free_entities.pop().unwrap_or_else(|| {
            let id = self.next_entity;
            self.next_entity = self.next_entity.wrapping_add(1);
            id
        });

        self.transforms
            .insert(entity, TransformComponent::default());
        self.names.insert(
            entity,
            NameComponent {
                name: format!("Entity {entity}"),
            },
        );
        self.visibility
            .insert(entity, VisibilityComponent::default());
        entity
    }

    /// Destroys a single entity and cleans up its hierarchy links.
    pub fn destroy_entity(&mut self, entity: Entity) -> bool {
        if !self.is_valid(entity) {
            return false;
        }

        let parent = self.get_parent(entity);
        if parent != INVALID_ENTITY {
            if let Some(children) = self.children.get_mut(&parent) {
                children.children.retain(|child| *child != entity);
            }
        }

        if let Some(children) = self.children.remove(&entity) {
            for child in children.children {
                if self
                    .parents
                    .get(&child)
                    .is_some_and(|parent| parent.parent == entity)
                {
                    self.parents.remove(&child);
                }
            }
        }

        self.transforms.remove(&entity);
        self.sprites.remove(&entity);
        self.velocities.remove(&entity);
        self.tags.remove(&entity);
        self.healths.remove(&entity);
        self.colliders.remove(&entity);
        self.scripts.remove(&entity);
        self.names.remove(&entity);
        self.parents.remove(&entity);
        self.visibility.remove(&entity);

        if !self.free_entities.contains(&entity) {
            self.free_entities.push(entity);
        }
        true
    }

    /// Destroys the entity together with the whole subtree.
    pub fn destroy_entity_recursive(&mut self, entity: Entity) -> bool {
        if !self.is_valid(entity) {
            return false;
        }
        let mut stack = vec![entity];
        let mut all = Vec::new();
        while let Some(current) = stack.pop() {
            if !self.is_valid(current) {
                continue;
            }
            all.push(current);
            stack.extend(self.get_children(current));
        }
        for id in all {
            self.destroy_entity(id);
        }
        true
    }

    pub fn is_valid(&self, entity: Entity) -> bool {
        entity != INVALID_ENTITY && self.transforms.contains_key(&entity)
    }

    /// All valid entity ids in ascending order (stable UI order).
    pub fn entity_ids(&self) -> Vec<Entity> {
        let mut ids: Vec<Entity> = self.transforms.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    // ------------------------------------------------------------------
    // Transform
    // ------------------------------------------------------------------

    pub fn set_position(&mut self, entity: Entity, position: Vec2) {
        if let Some(transform) = self.transforms.get_mut(&entity) {
            transform.position = position;
        }
    }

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

    pub fn get_scale(&self, entity: Entity) -> Vec2 {
        self.transforms
            .get(&entity)
            .map(|transform| transform.scale)
            .unwrap_or(Vec2::ONE)
    }

    // ------------------------------------------------------------------
    // Sprite
    // ------------------------------------------------------------------

    /// Assigns a texture path to an entity, creating a sprite component when
    /// needed. An empty path clears the assigned texture.
    pub fn set_texture(&mut self, entity: Entity, path: impl Into<String>) {
        if !self.is_valid(entity) {
            return;
        }
        let sprite = self.sprites.entry(entity).or_default();
        sprite.texture_path = path.into();
    }

    pub fn clear_texture(&mut self, entity: Entity) {
        if let Some(sprite) = self.sprites.get_mut(&entity) {
            sprite.texture_path.clear();
        }
    }

    pub fn get_sprite(&self, entity: Entity) -> Option<&SpriteComponent> {
        self.sprites.get(&entity)
    }

    pub fn get_sprite_mut(&mut self, entity: Entity) -> Option<&mut SpriteComponent> {
        self.sprites.get_mut(&entity)
    }

    pub fn set_velocity(&mut self, entity: Entity, velocity: Vec2) {
        self.velocities.entry(entity).or_default().velocity = velocity;
    }

    pub fn get_velocity(&self, entity: Entity) -> Vec2 {
        self.velocities
            .get(&entity)
            .map(|velocity| velocity.velocity)
            .unwrap_or(Vec2::ZERO)
    }

    pub fn sprite_count(&self) -> usize {
        self.sprites.len()
    }

    // ------------------------------------------------------------------
    // Hierarchy
    // ------------------------------------------------------------------

    /// Parents `child` to `parent`. Rejects self-parenting and cycles.
    pub fn set_parent(&mut self, child: Entity, parent: Entity) -> bool {
        if child == parent || !self.is_valid(child) || !self.is_valid(parent) {
            return false;
        }
        if self.is_ancestor_of(child, parent) {
            return false;
        }

        let old_parent = self.get_parent(child);
        if old_parent != INVALID_ENTITY {
            if let Some(children) = self.children.get_mut(&old_parent) {
                children.children.retain(|candidate| *candidate != child);
            }
        }

        self.parents.insert(child, ParentComponent { parent });
        let children = self.children.entry(parent).or_default();
        if !children.children.contains(&child) {
            children.children.push(child);
        }
        true
    }

    pub fn remove_parent(&mut self, child: Entity) {
        let parent = self.get_parent(child);
        if parent != INVALID_ENTITY {
            if let Some(children) = self.children.get_mut(&parent) {
                children.children.retain(|candidate| *candidate != child);
            }
            self.parents.remove(&child);
        }
    }

    pub fn get_parent(&self, entity: Entity) -> Entity {
        self.parents
            .get(&entity)
            .map(|parent| parent.parent)
            .filter(|parent| *parent != INVALID_ENTITY)
            .unwrap_or(INVALID_ENTITY)
    }

    pub fn get_children(&self, entity: Entity) -> Vec<Entity> {
        self.children
            .get(&entity)
            .map(|children| children.children.clone())
            .unwrap_or_default()
    }

    /// Root entities (no parent), sorted by id.
    pub fn get_root_entities(&self) -> Vec<Entity> {
        let mut roots: Vec<Entity> = self
            .transforms
            .keys()
            .copied()
            .filter(|entity| self.get_parent(*entity) == INVALID_ENTITY)
            .collect();
        roots.sort_unstable();
        roots
    }

    pub fn is_ancestor_of(&self, ancestor: Entity, mut entity: Entity) -> bool {
        let mut steps = 0usize;
        while entity != INVALID_ENTITY && steps < 100_000 {
            if entity == ancestor {
                return true;
            }
            entity = self.get_parent(entity);
            steps += 1;
        }
        false
    }

    // ------------------------------------------------------------------
    // Names
    // ------------------------------------------------------------------

    pub fn set_entity_name(&mut self, entity: Entity, name: impl Into<String>) {
        if !self.is_valid(entity) {
            return;
        }
        self.names.entry(entity).or_default().name = name.into();
    }

    pub fn get_entity_name(&self, entity: Entity) -> String {
        self.names
            .get(&entity)
            .map(|name| name.name.clone())
            .unwrap_or_else(|| format!("Entity {entity}"))
    }

    /// Creates a copy of an entity with all known components.
    pub fn duplicate_entity(&mut self, entity: Entity) -> Option<Entity> {
        if !self.is_valid(entity) {
            return None;
        }
        let copy = self.create_entity();

        if let Some(transform) = self.transforms.get(&entity).cloned() {
            let mut transform = transform;
            transform.position += Vec2::new(16.0, 16.0);
            self.transforms.insert(copy, transform);
        }
        if let Some(sprite) = self.sprites.get(&entity).cloned() {
            self.sprites.insert(copy, sprite);
        }
        if let Some(velocity) = self.velocities.get(&entity).cloned() {
            self.velocities.insert(copy, velocity);
        }
        if let Some(tag) = self.tags.get(&entity).cloned() {
            self.tags.insert(copy, tag);
        }
        if let Some(health) = self.healths.get(&entity).cloned() {
            self.healths.insert(copy, health);
        }
        if let Some(collider) = self.colliders.get(&entity).cloned() {
            self.colliders.insert(copy, collider);
        }
        if let Some(script) = self.scripts.get(&entity).cloned() {
            self.scripts.insert(copy, script);
        }

        let name = format!("{} (Copy)", self.get_entity_name(entity));
        self.set_entity_name(copy, name);

        let parent = self.get_parent(entity);
        if parent != INVALID_ENTITY {
            self.set_parent(copy, parent);
        }

        Some(copy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_and_destroy_entities() {
        let mut scene = Scene::new();
        let a = scene.create_entity();
        let b = scene.create_entity();
        assert!(scene.is_valid(a));
        assert!(scene.is_valid(b));
        assert_eq!(scene.entity_count(), 2);

        assert!(scene.destroy_entity(a));
        assert!(!scene.is_valid(a));
        assert!(scene.is_valid(b));

        let c = scene.create_entity();
        assert_eq!(c, a, "freed ids are reused");
        assert_eq!(scene.entity_count(), 2);
    }

    #[test]
    fn hierarchy_operations() {
        let mut scene = Scene::new();
        let parent = scene.create_entity();
        let child = scene.create_entity();
        let grandchild = scene.create_entity();

        assert!(scene.set_parent(child, parent));
        assert!(scene.set_parent(grandchild, child));
        assert_eq!(scene.get_parent(child), parent);
        assert_eq!(scene.get_children(parent), vec![child]);
        assert!(scene.is_ancestor_of(parent, grandchild));

        assert!(!scene.set_parent(parent, grandchild), "cycles are rejected");
        assert!(
            !scene.set_parent(parent, parent),
            "self-parenting is rejected"
        );

        let roots = scene.get_root_entities();
        assert_eq!(roots, vec![parent]);
    }

    #[test]
    fn destroying_entity_orphans_children() {
        let mut scene = Scene::new();
        let parent = scene.create_entity();
        let child = scene.create_entity();
        scene.set_parent(child, parent);

        scene.destroy_entity(parent);
        assert!(scene.is_valid(child));
        assert_eq!(scene.get_parent(child), INVALID_ENTITY);
        assert!(scene.get_root_entities().contains(&child));
    }

    #[test]
    fn recursive_destroy_removes_subtree() {
        let mut scene = Scene::new();
        let a = scene.create_entity();
        let b = scene.create_entity();
        let c = scene.create_entity();
        scene.set_parent(b, a);
        scene.set_parent(c, b);

        scene.destroy_entity_recursive(a);
        assert_eq!(scene.entity_count(), 0);
    }

    #[test]
    fn duplicate_copies_components() {
        let mut scene = Scene::new();
        let entity = scene.create_entity();
        scene.set_position(entity, Vec2::new(10.0, 20.0));
        scene.set_texture(entity, "hero.png");
        scene.set_entity_name(entity, "Hero");

        let copy = scene.duplicate_entity(entity).unwrap();
        assert_ne!(copy, entity);
        assert_eq!(scene.get_position(copy), Vec2::new(26.0, 36.0));
        assert_eq!(
            scene.get_sprite(copy).unwrap().texture_path,
            "hero.png".to_string()
        );
        assert_eq!(scene.get_entity_name(copy), "Hero (Copy)");
    }
}
