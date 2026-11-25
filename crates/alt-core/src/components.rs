use crate::entity::Entity;
use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Div, Mul, Sub, SubAssign};

/// A 2D vector used for positions, scales, velocities and sizes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0 };

    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub fn splat(value: f32) -> Self {
        Self::new(value, value)
    }

    #[must_use]
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    #[must_use]
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    #[must_use]
    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }

    /// Returns a unit vector, or [`Vec2::ZERO`] for a zero-length vector.
    #[must_use]
    pub fn normalized(self) -> Self {
        let length = self.length();
        if length > f32::EPSILON {
            self / length
        } else {
            Self::ZERO
        }
    }

    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }

    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl Default for Vec2 {
    fn default() -> Self {
        Self::ZERO
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Mul<Vec2> for f32 {
    type Output = Vec2;

    fn mul(self, rhs: Vec2) -> Vec2 {
        rhs * self
    }
}

impl Div<f32> for Vec2 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self::new(self.x / rhs, self.y / rhs)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

/// RGBA color with floating-point channels in the `0.0..=1.0` range.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0, 1.0);
    pub const TRANSPARENT: Self = Self::new(0.0, 0.0, 0.0, 0.0);

    #[must_use]
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    #[must_use]
    pub const fn from_array(value: [f32; 4]) -> Self {
        Self::new(value[0], value[1], value[2], value[3])
    }

    #[must_use]
    pub const fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    #[must_use]
    pub fn to_rgba_u8(self) -> (u8, u8, u8, u8) {
        let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
        (
            channel(self.r),
            channel(self.g),
            channel(self.b),
            channel(self.a),
        )
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::WHITE
    }
}

/// Human-readable entity name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Name(pub String);

impl Default for Name {
    fn default() -> Self {
        Self("Entity".to_string())
    }
}

/// Position, rotation (degrees) and scale of an entity.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
}

impl Transform {
    /// Builds a transform from a world position with identity rotation and scale.
    #[must_use]
    pub const fn from_position(position: Vec2) -> Self {
        Self {
            position,
            rotation: 0.0,
            scale: Vec2::ONE,
        }
    }

    /// Combines a parent transform with a local child transform.
    ///
    /// The engine stores 2D transforms as position, rotation and scale. A
    /// non-uniformly scaled parent with a rotated child would produce shear,
    /// which this representation cannot express, so scale is composed
    /// component-wise (the same approximation used by most 2D engines).
    #[must_use]
    pub fn compose(parent: Self, child: Self) -> Self {
        Self {
            position: parent.transform_point(child.position),
            rotation: parent.rotation + child.rotation,
            scale: Vec2::new(
                parent.scale.x * child.scale.x,
                parent.scale.y * child.scale.y,
            ),
        }
    }

    /// Transforms a point from this transform's local space into its parent space.
    #[must_use]
    pub fn transform_point(self, point: Vec2) -> Vec2 {
        let scaled = Vec2::new(point.x * self.scale.x, point.y * self.scale.y);
        let (sin, cos) = self.rotation.to_radians().sin_cos();
        Vec2::new(
            self.position.x + scaled.x * cos - scaled.y * sin,
            self.position.y + scaled.x * sin + scaled.y * cos,
        )
    }

    /// Converts a point from parent space into this transform's local space.
    ///
    /// A zero scale has no inverse; the corresponding component becomes `0.0`
    /// instead of producing infinities.
    #[must_use]
    pub fn inverse_transform_point(self, point: Vec2) -> Vec2 {
        let offset = point - self.position;
        let (sin, cos) = (-self.rotation.to_radians()).sin_cos();
        let rotated = Vec2::new(
            offset.x * cos - offset.y * sin,
            offset.x * sin + offset.y * cos,
        );
        let inverse = |value: f32, scale: f32| {
            if scale.abs() > f32::EPSILON {
                value / scale
            } else {
                0.0
            }
        };
        Vec2::new(
            inverse(rotated.x, self.scale.x),
            inverse(rotated.y, self.scale.y),
        )
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Parent(pub Entity);

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Children(pub Vec<Entity>);

/// Optional renderable part of an entity. The texture itself is cached by the
/// renderer; the scene stores only the path so it stays serializable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sprite {
    pub texture_path: String,
    pub layer: i32,
    pub visible: bool,
    pub tint: Color,
}

impl Sprite {
    #[must_use]
    pub fn has_texture(&self) -> bool {
        !self.texture_path.trim().is_empty()
    }
}

impl Default for Sprite {
    fn default() -> Self {
        Self {
            texture_path: String::new(),
            layer: 0,
            visible: true,
            tint: Color::WHITE,
        }
    }
}

/// Per-entity visibility and hierarchy expansion state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Visibility {
    pub visible_in_editor: bool,
    pub visible_in_game: bool,
    pub expanded_in_hierarchy: bool,
}

impl Default for Visibility {
    fn default() -> Self {
        Self {
            visible_in_editor: true,
            visible_in_game: true,
            expanded_in_hierarchy: true,
        }
    }
}

/// Gameplay tag, for example `"Player"` or `"Enemy"`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Tag(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Health {
    pub current_health: f32,
    pub max_health: f32,
    pub is_invulnerable: bool,
    pub invulnerability_time: f32,
}

impl Default for Health {
    fn default() -> Self {
        Self {
            current_health: 100.0,
            max_health: 100.0,
            is_invulnerable: false,
            invulnerability_time: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Velocity {
    pub velocity: Vec2,
    pub damping: f32,
    pub max_speed: f32,
}

impl Default for Velocity {
    fn default() -> Self {
        Self {
            velocity: Vec2::ZERO,
            damping: 0.0,
            max_speed: 1000.0,
        }
    }
}

/// Visual-script component. The graph is stored as JSON until the node editor
/// is implemented in Phase 5.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Script {
    pub graph_name: String,
    pub graph_data: String,
    pub enabled: bool,
}

impl Default for Script {
    fn default() -> Self {
        Self {
            graph_name: String::new(),
            graph_data: String::new(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColliderShape {
    Rectangle,
    Circle,
}

impl ColliderShape {
    #[must_use]
    pub const fn from_index(index: i32) -> Self {
        if index >= 1 {
            Self::Circle
        } else {
            Self::Rectangle
        }
    }

    #[must_use]
    pub const fn to_index(self) -> i32 {
        match self {
            Self::Rectangle => 0,
            Self::Circle => 1,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rectangle => "Rectangle",
            Self::Circle => "Circle",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Collider {
    pub shape: ColliderShape,
    pub size: Vec2,
    pub offset: Vec2,
    pub radius: f32,
    pub is_trigger: bool,
    pub is_static: bool,
}

impl Default for Collider {
    fn default() -> Self {
        Self {
            shape: ColliderShape::Rectangle,
            size: Vec2::new(32.0, 32.0),
            offset: Vec2::ZERO,
            radius: 16.0,
            is_trigger: false,
            is_static: false,
        }
    }
}

impl std::fmt::Display for Entity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec2_math() {
        let vector = Vec2::new(3.0, 4.0);
        assert_eq!(vector.length(), 5.0);
        assert_eq!(vector.normalized(), Vec2::new(0.6, 0.8));
        assert_eq!(Vec2::ZERO.normalized(), Vec2::ZERO);
        assert_eq!(
            (Vec2::new(1.0, 2.0) + Vec2::new(2.0, 3.0)).length_squared(),
            34.0
        );
    }

    #[test]
    fn color_converts_to_u8() {
        assert_eq!(Color::WHITE.to_rgba_u8(), (255, 255, 255, 255));
        assert_eq!(Color::TRANSPARENT.to_rgba_u8(), (0, 0, 0, 0));
        assert_eq!(
            Color::new(0.5, 0.0, 1.0, 1.0).to_rgba_u8(),
            (128, 0, 255, 255)
        );
    }

    #[test]
    fn component_defaults_are_sane() {
        assert!(Script::default().enabled);
        assert_eq!(Transform::default().scale, Vec2::ONE);
        assert!(Visibility::default().visible_in_editor);
        assert!(!Collider::default().is_static);
    }

    #[test]
    fn transform_point_applies_scale_rotation_and_translation() {
        let transform = Transform {
            position: Vec2::new(10.0, 20.0),
            rotation: 90.0,
            scale: Vec2::new(2.0, 3.0),
        };
        let point = transform.transform_point(Vec2::new(1.0, 2.0));
        // Scale -> (2, 6), rotate 90 degrees -> (-6, 2), translate -> (4, 22).
        assert!((point.x - 4.0).abs() < 0.001);
        assert!((point.y - 22.0).abs() < 0.001);
    }

    #[test]
    fn inverse_transform_point_roundtrips() {
        let transform = Transform {
            position: Vec2::new(-15.0, 40.0),
            rotation: 33.0,
            scale: Vec2::new(1.5, 0.75),
        };
        let point = Vec2::new(7.0, -3.0);
        let back = transform.inverse_transform_point(transform.transform_point(point));
        assert!((back.x - point.x).abs() < 0.001);
        assert!((back.y - point.y).abs() < 0.001);
    }

    #[test]
    fn compose_parent_and_child() {
        let parent = Transform {
            position: Vec2::new(100.0, 50.0),
            rotation: 90.0,
            scale: Vec2::new(2.0, 2.0),
        };
        let child = Transform {
            position: Vec2::new(10.0, 0.0),
            rotation: 45.0,
            scale: Vec2::new(0.5, 0.5),
        };
        let world = Transform::compose(parent, child);
        // Child offset (10, 0) is scaled to (20, 0) and rotated to (0, 20).
        assert!((world.position.x - 100.0).abs() < 0.001);
        assert!((world.position.y - 70.0).abs() < 0.001);
        assert!((world.rotation - 135.0).abs() < 0.001);
        assert_eq!(world.scale, Vec2::new(1.0, 1.0));
    }

    #[test]
    fn inverse_transform_handles_zero_scale() {
        let transform = Transform {
            position: Vec2::new(5.0, 5.0),
            rotation: 0.0,
            scale: Vec2::new(0.0, 1.0),
        };
        assert_eq!(
            transform.inverse_transform_point(Vec2::new(10.0, 10.0)),
            Vec2::new(0.0, 5.0)
        );
    }
}
