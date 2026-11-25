use crate::components::Vec2;
use crate::entity::{Entity, INVALID_ENTITY};
use crate::scene::Scene;

/// Abstract movement input for a player-controlled entity.
///
/// Both the editor's play mode and the exported player map keyboard keys onto
/// this type, so gameplay code never depends on a specific input backend.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovementInput {
    pub horizontal: f32,
    pub vertical: f32,
}

impl MovementInput {
    #[must_use]
    pub const fn new(horizontal: f32, vertical: f32) -> Self {
        Self {
            horizontal,
            vertical,
        }
    }

    /// Normalized direction from the input axes. Diagonal input is not faster.
    #[must_use]
    pub fn direction(self) -> Vec2 {
        Vec2::new(self.horizontal, self.vertical).normalized()
    }

    #[must_use]
    pub fn is_active(self) -> bool {
        self.horizontal.abs() > f32::EPSILON || self.vertical.abs() > f32::EPSILON
    }
}

/// Sets an entity's velocity from abstract movement input.
///
/// A missing velocity component is created so scenes authored before the
/// component existed can still be controlled. Invalid handles are ignored.
pub fn drive_entity(scene: &mut Scene, entity: Entity, input: MovementInput, speed: f32) {
    if !scene.is_valid(entity) || !speed.is_finite() || speed < 0.0 {
        return;
    }

    let target = if input.is_active() {
        input.direction() * speed
    } else {
        Vec2::ZERO
    };
    scene.velocities.entry(entity).or_default().velocity = target;
}

/// Finds the conventional player entity.
///
/// The search order is: a `Player` tag, the name `Player`, then the first
/// entity with a velocity component. Returns [`INVALID_ENTITY`] when the scene
/// has no suitable entity.
#[must_use]
pub fn find_player_entity(scene: &Scene) -> Entity {
    for entity in scene.entity_ids() {
        if scene
            .tags
            .get(&entity)
            .is_some_and(|tag| tag.0.eq_ignore_ascii_case("player"))
        {
            return entity;
        }
    }

    for entity in scene.entity_ids() {
        if scene.get_entity_name(entity).eq_ignore_ascii_case("player") {
            return entity;
        }
    }

    scene
        .entity_ids()
        .into_iter()
        .find(|entity| scene.velocities.contains_key(entity))
        .unwrap_or(INVALID_ENTITY)
}

/// Integrates velocity and applies damping for every entity that has both a
/// velocity and a transform.
pub fn movement_update(scene: &mut Scene, delta_time: f32) {
    if !delta_time.is_finite() || delta_time <= 0.0 {
        return;
    }

    let entities: Vec<Entity> = scene.velocities.keys().copied().collect();
    for entity in entities {
        let Some(velocity) = scene.velocities.get(&entity).copied() else {
            continue;
        };

        if let Some(transform) = scene.transforms.get_mut(&entity) {
            transform.position += velocity.velocity * delta_time;
        }

        let Some(velocity) = scene.velocities.get_mut(&entity) else {
            continue;
        };
        if velocity.damping > 0.0 {
            let factor = (1.0 - velocity.damping * delta_time).clamp(0.0, 1.0);
            velocity.velocity = velocity.velocity * factor;
        }

        let speed = velocity.velocity.length();
        let max_speed = velocity.max_speed.max(0.0);
        if speed > max_speed && speed > f32::EPSILON {
            velocity.velocity = velocity.velocity * (max_speed / speed);
        }
    }
}

/// Returns sprite entities ordered back-to-front. Ties are broken by entity
/// index so the result is deterministic across runs.
#[must_use]
pub fn get_render_order(scene: &Scene) -> Vec<Entity> {
    let mut entities: Vec<Entity> = scene
        .sprites
        .iter()
        .filter(|(_, sprite)| sprite.has_texture() && sprite.visible)
        .map(|(entity, _)| *entity)
        .filter(|entity| scene.transforms.contains_key(entity))
        .collect();

    entities.sort_by_key(|entity| {
        (
            scene.sprites.get(entity).map_or(0, |sprite| sprite.layer),
            entity.index,
        )
    });
    entities
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{Sprite, Transform, Vec2, Velocity};

    #[test]
    fn movement_integrates_velocity() {
        let mut scene = Scene::new("Test");
        let entity = scene.create_entity();
        scene.velocities.insert(
            entity,
            Velocity {
                velocity: Vec2::new(10.0, -5.0),
                damping: 0.0,
                max_speed: 1000.0,
            },
        );

        movement_update(&mut scene, 0.5);
        assert_eq!(scene.get_position(entity), Vec2::new(5.0, -2.5));
    }

    #[test]
    fn movement_applies_damping_and_speed_limit() {
        let mut scene = Scene::new("Test");
        let entity = scene.create_entity();
        scene.velocities.insert(
            entity,
            Velocity {
                velocity: Vec2::new(100.0, 0.0),
                damping: 0.5,
                max_speed: 10.0,
            },
        );

        movement_update(&mut scene, 0.1);
        let velocity = scene.velocities.get(&entity).unwrap();
        assert!((velocity.velocity.length() - 10.0).abs() < 0.001);
    }

    #[test]
    fn movement_ignores_invalid_delta_time() {
        let mut scene = Scene::new("Test");
        let entity = scene.create_entity();
        scene.velocities.insert(entity, Velocity::default());
        movement_update(&mut scene, f32::NAN);
        movement_update(&mut scene, -1.0);
        assert_eq!(scene.get_position(entity), Vec2::ZERO);
    }

    #[test]
    fn render_order_is_sorted_by_layer_and_index() {
        let mut scene = Scene::new("Test");
        let a = scene.create_entity();
        let b = scene.create_entity();
        let c = scene.create_entity();
        scene.sprites.insert(
            a,
            Sprite {
                texture_path: "a.png".to_string(),
                layer: 5,
                ..Sprite::default()
            },
        );
        scene.sprites.insert(
            b,
            Sprite {
                texture_path: "b.png".to_string(),
                layer: 1,
                ..Sprite::default()
            },
        );
        scene.sprites.insert(
            c,
            Sprite {
                texture_path: "c.png".to_string(),
                layer: 5,
                ..Sprite::default()
            },
        );

        assert_eq!(get_render_order(&scene), vec![b, a, c]);
    }

    #[test]
    fn hidden_sprites_are_not_rendered() {
        let mut scene = Scene::new("Test");
        let entity = scene.create_entity();
        scene.sprites.insert(
            entity,
            Sprite {
                texture_path: "a.png".to_string(),
                visible: false,
                ..Sprite::default()
            },
        );
        assert!(get_render_order(&scene).is_empty());
        scene.transforms.remove(&entity);
        assert!(get_render_order(&scene).is_empty());
    }

    #[test]
    fn transform_default_is_inserted_on_create() {
        let mut scene = Scene::new("Test");
        let entity = scene.create_entity();
        assert_eq!(scene.get_transform(entity), Some(&Transform::default()));
    }

    #[test]
    fn drive_entity_sets_normalized_velocity() {
        let mut scene = Scene::new("Test");
        let entity = scene.create_entity();
        drive_entity(&mut scene, entity, MovementInput::new(1.0, 1.0), 100.0);
        let velocity = scene.get_velocity(entity);
        assert!((velocity.length() - 100.0).abs() < 0.001);
        assert!((velocity.x - velocity.y).abs() < 0.001);

        drive_entity(&mut scene, entity, MovementInput::default(), 100.0);
        assert_eq!(scene.get_velocity(entity), Vec2::ZERO);
    }

    #[test]
    fn drive_entity_ignores_invalid_handles_and_negative_speed() {
        let mut scene = Scene::new("Test");
        let entity = scene.create_entity();
        drive_entity(
            &mut scene,
            INVALID_ENTITY,
            MovementInput::new(1.0, 0.0),
            10.0,
        );
        drive_entity(&mut scene, entity, MovementInput::new(1.0, 0.0), f32::NAN);
        drive_entity(&mut scene, entity, MovementInput::new(1.0, 0.0), -1.0);
        assert_eq!(scene.get_velocity(entity), Vec2::ZERO);

        drive_entity(&mut scene, entity, MovementInput::new(1.0, 0.0), 10.0);
        assert!(scene.get_velocity(entity).length() > 0.0);
        drive_entity(&mut scene, entity, MovementInput::new(1.0, 0.0), 0.0);
        assert_eq!(scene.get_velocity(entity), Vec2::ZERO);
    }

    #[test]
    fn find_player_prefers_tag_then_name_then_velocity() {
        let mut scene = Scene::new("Test");
        let named = scene.create_entity();
        let tagged = scene.create_entity();
        let moving = scene.create_entity();
        scene.set_entity_name(named, "Player");
        scene
            .tags
            .insert(tagged, crate::components::Tag("player".to_string()));
        scene
            .velocities
            .insert(moving, crate::components::Velocity::default());

        assert_eq!(find_player_entity(&scene), tagged);

        scene.tags.clear();
        assert_eq!(find_player_entity(&scene), named);

        scene.set_entity_name(named, "Hero");
        assert_eq!(find_player_entity(&scene), moving);

        scene.velocities.clear();
        assert_eq!(find_player_entity(&scene), INVALID_ENTITY);
    }
}
