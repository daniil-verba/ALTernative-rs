use crate::scene::Scene;

/// Integrates velocity into transform positions, applies damping and clamps
/// the maximum speed. Mirrors the original `MovementSystem`.
pub fn movement_update(scene: &mut Scene, delta_time: f32) {
    if delta_time <= 0.0 {
        return;
    }

    let entity_ids: Vec<u32> = scene.velocities.keys().copied().collect();
    let Scene {
        transforms,
        velocities,
        ..
    } = scene;

    for entity in entity_ids {
        let (Some(transform), Some(velocity)) =
            (transforms.get_mut(&entity), velocities.get_mut(&entity))
        else {
            continue;
        };

        transform.position += velocity.velocity * delta_time;

        if velocity.damping > 0.0 {
            let factor = (1.0 - velocity.damping * delta_time).max(0.0);
            velocity.velocity = velocity.velocity * factor;
            if velocity.velocity.x.abs() < 0.1 {
                velocity.velocity.x = 0.0;
            }
            if velocity.velocity.y.abs() < 0.1 {
                velocity.velocity.y = 0.0;
            }
        }

        if velocity.max_speed > 0.0 {
            let speed = velocity.velocity.length();
            if speed > velocity.max_speed {
                velocity.velocity = velocity.velocity / speed * velocity.max_speed;
            }
        }
    }
}

/// Returns entity ids sorted by sprite layer (back to front), then by id.
/// Invisible sprites and sprites without a texture are skipped.
pub fn sprites_in_draw_order(scene: &Scene) -> Vec<u32> {
    let mut entities: Vec<u32> = scene
        .sprites
        .iter()
        .filter(|(_, sprite)| sprite.visible && sprite.has_texture())
        .map(|(entity, _)| *entity)
        .filter(|entity| scene.transforms.contains_key(entity))
        .collect();

    entities.sort_by(|a, b| {
        let layer_a = scene.sprites.get(a).map(|s| s.layer).unwrap_or(0);
        let layer_b = scene.sprites.get(b).map(|s| s.layer).unwrap_or(0);
        layer_a.cmp(&layer_b).then_with(|| a.cmp(b))
    });
    entities
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::Vec2;

    #[test]
    fn velocity_moves_entity() {
        let mut scene = Scene::new();
        let entity = scene.create_entity();
        scene.set_velocity(entity, Vec2::new(100.0, -50.0));

        movement_update(&mut scene, 0.5);

        assert_eq!(scene.get_position(entity), Vec2::new(50.0, -25.0));
    }

    #[test]
    fn max_speed_is_enforced() {
        let mut scene = Scene::new();
        let entity = scene.create_entity();
        scene.set_velocity(entity, Vec2::new(1000.0, 0.0));
        scene.velocities.get_mut(&entity).unwrap().max_speed = 100.0;

        movement_update(&mut scene, 0.0);
        movement_update(&mut scene, 1.0);

        assert!((scene.get_velocity(entity).length() - 100.0).abs() < 0.001);
    }

    #[test]
    fn damping_slows_entity_down() {
        let mut scene = Scene::new();
        let entity = scene.create_entity();
        scene.set_velocity(entity, Vec2::new(100.0, 0.0));
        scene.velocities.get_mut(&entity).unwrap().damping = 0.5;

        movement_update(&mut scene, 1.0);

        assert!((scene.get_velocity(entity).x - 50.0).abs() < 0.001);
    }

    #[test]
    fn sprites_are_sorted_by_layer() {
        let mut scene = Scene::new();
        let back = scene.create_entity();
        let front = scene.create_entity();
        scene.set_texture(back, "back.png");
        scene.set_texture(front, "front.png");
        scene.sprites.get_mut(&back).unwrap().layer = -1;
        scene.sprites.get_mut(&front).unwrap().layer = 10;

        assert_eq!(sprites_in_draw_order(&scene), vec![back, front]);
    }
}
