use crate::entity::{Entity, INVALID_ENTITY};
use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Div, Mul, Sub, SubAssign};

/// A 2D vector used for positions, scales and velocities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }

    pub fn normalized(self) -> Self {
        let len = self.length();
        if len > f32::EPSILON {
            self / len
        } else {
            Self::ZERO
        }
    }

    pub fn splat(value: f32) -> Self {
        Self::new(value, value)
    }

    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Mul<Vec2> for f32 {
    type Output = Vec2;
    fn mul(self, rhs: Vec2) -> Self::Output {
        rhs * self
    }
}

impl Div<f32> for Vec2 {
    type Output = Self;
    fn div(self, rhs: f32) -> Self::Output {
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

/// RGBA color with 8 bits per channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const WHITE: Self = Self::rgba(255, 255, 255, 255);
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    pub const GREEN: Self = Self::rgba(0, 255, 0, 255);
    pub const BLUE: Self = Self::rgba(0, 100, 255, 255);
    pub const YELLOW: Self = Self::rgba(255, 255, 0, 255);
    pub const MAGENTA: Self = Self::rgba(255, 0, 255, 255);

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::rgba(r, g, b, 255)
    }

    pub const fn to_array(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub const fn from_array(value: [u8; 4]) -> Self {
        Self::rgba(value[0], value[1], value[2], value[3])
    }

    pub const fn to_f32_array(self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        ]
    }

    pub fn from_f32_array(value: [f32; 4]) -> Self {
        let channel = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Self::rgba(
            channel(value[0]),
            channel(value[1]),
            channel(value[2]),
            channel(value[3]),
        )
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::WHITE
    }
}

/// Position, rotation (degrees) and scale of an entity.
#[derive(Clone, Debug, PartialEq)]
pub struct TransformComponent {
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
}

impl Default for TransformComponent {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
        }
    }
}

/// Optional renderable part of an entity. The texture itself is cached by the
/// renderer; the scene only stores the path so it stays serializable.
#[derive(Clone, Debug, PartialEq)]
pub struct SpriteComponent {
    pub texture_path: String,
    pub layer: i32,
    pub visible: bool,
    pub tint: Color,
}

impl Default for SpriteComponent {
    fn default() -> Self {
        Self {
            texture_path: String::new(),
            layer: 0,
            visible: true,
            tint: Color::WHITE,
        }
    }
}

impl SpriteComponent {
    pub fn has_texture(&self) -> bool {
        !self.texture_path.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VelocityComponent {
    pub velocity: Vec2,
    pub max_speed: f32,
    pub damping: f32,
}

impl Default for VelocityComponent {
    fn default() -> Self {
        Self {
            velocity: Vec2::ZERO,
            max_speed: 1000.0,
            damping: 0.0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TagComponent {
    pub tag: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptComponent {
    pub graph_name: String,
    /// JSON representation of the visual script graph.
    pub graph_data: String,
    pub enabled: bool,
}

impl ScriptComponent {
    pub fn new() -> Self {
        Self {
            graph_name: "New Script".to_string(),
            graph_data: String::new(),
            enabled: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HealthComponent {
    pub current_health: i32,
    pub max_health: i32,
    pub is_invulnerable: bool,
    pub invulnerability_time: f32,
}

impl Default for HealthComponent {
    fn default() -> Self {
        Self {
            current_health: 100,
            max_health: 100,
            is_invulnerable: false,
            invulnerability_time: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColliderShape {
    #[default]
    Box,
    Circle,
}

impl ColliderShape {
    pub fn as_index(self) -> f32 {
        match self {
            Self::Box => 0.0,
            Self::Circle => 1.0,
        }
    }

    pub fn from_index(value: f32) -> Self {
        if value >= 0.5 {
            Self::Circle
        } else {
            Self::Box
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Box => "Box",
            Self::Circle => "Circle",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColliderComponent {
    pub shape: ColliderShape,
    pub size: Vec2,
    pub radius: f32,
    pub offset: Vec2,
    pub is_trigger: bool,
    pub is_static: bool,
}

impl Default for ColliderComponent {
    fn default() -> Self {
        Self {
            shape: ColliderShape::Box,
            size: Vec2::new(32.0, 32.0),
            radius: 16.0,
            offset: Vec2::ZERO,
            is_trigger: false,
            is_static: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NameComponent {
    pub name: String,
}

impl Default for NameComponent {
    fn default() -> Self {
        Self {
            name: "Entity".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParentComponent {
    pub parent: Entity,
}

impl Default for ParentComponent {
    fn default() -> Self {
        Self {
            parent: INVALID_ENTITY,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChildrenComponent {
    pub children: Vec<Entity>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisibilityComponent {
    pub visible_in_editor: bool,
    pub visible_in_game: bool,
    pub expanded_in_hierarchy: bool,
}

impl Default for VisibilityComponent {
    fn default() -> Self {
        Self {
            visible_in_editor: true,
            visible_in_game: true,
            expanded_in_hierarchy: true,
        }
    }
}
