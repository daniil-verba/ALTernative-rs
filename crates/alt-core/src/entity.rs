use serde::{Deserialize, Serialize};

/// Sentinel value for an invalid or missing entity.
pub const INVALID_ENTITY: Entity = Entity {
    index: u32::MAX,
    generation: u32::MAX,
};

/// Unique identifier of an entity.
/// Consists of an index and a generation, preventing access to newer entities
/// through stale, dangling references.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Entity {
    pub index: u32,
    pub generation: u32,
}

impl Entity {
    /// Creates a new entity with the given index and generation.
    #[must_use]
    pub const fn new(index: u32, generation: u32) -> Self {
        Self { index, generation }
    }

    /// Returns whether the entity is valid.
    #[must_use]
    pub const fn is_valid(self) -> bool {
        self.index != u32::MAX
    }
}

impl Default for Entity {
    fn default() -> Self {
        INVALID_ENTITY
    }
}
