use melon_macros::melon_block;

use crate::block::{BlockBehaviour, PathComputationType};

#[melon_block("minecraft:soul_sand")]
pub struct SoulSandBlock;

impl BlockBehaviour for SoulSandBlock {
    fn is_pathfindable(
        &self,
        _state: &melon_data::BlockState,
        _computation_type: PathComputationType,
    ) -> bool {
        false
    }
}
