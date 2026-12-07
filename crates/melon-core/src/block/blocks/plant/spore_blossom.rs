use crate::block::{BlockBehaviour, CanPlaceAtArgs};
use crate::block::{GetStateForNeighborUpdateArgs, blocks::plant::PlantBlockBase};
use melon_data::tag::Taggable;
use melon_data::{Block, BlockDirection, BlockStateId, tag};
use melon_macros::melon_block;
use melon_util::math::position::BlockPos;
use melon_world::world::BlockAccessor;

#[melon_block("minecraft:spore_blossom")]
pub struct SporeBlossomBlock;

impl BlockBehaviour for SporeBlossomBlock {
    fn can_place_at(&self, args: CanPlaceAtArgs<'_>) -> bool {
        <Self as PlantBlockBase>::can_place_at(self, args.block_accessor, args.position)
    }
    fn get_state_for_neighbor_update(
        &self,
        args: GetStateForNeighborUpdateArgs<'_>,
    ) -> BlockStateId {
        if args.direction == BlockDirection::Up
            && !<Self as PlantBlockBase>::can_place_at(self, args.world, args.position)
        {
            return Block::AIR.default_state.id;
        }
        args.state_id
    }
}
impl PlantBlockBase for SporeBlossomBlock {
    fn can_plant_on_top(
        &self,
        _block_accessor: &dyn melon_world::world::BlockAccessor,
        _pos: &melon_util::math::position::BlockPos,
    ) -> bool {
        false
    }
    fn can_place_at(&self, block_accessor: &dyn BlockAccessor, block_pos: &BlockPos) -> bool {
        let ceiling_state = block_accessor.get_block_state(&block_pos.up());
        let here_state = block_accessor.get_block_state(block_pos);
        ceiling_state.is_center_solid(BlockDirection::Down)
            && !melon_data::fluid::Fluid::of_block_state(here_state.id)
                .has_tag(&tag::Fluid::MINECRAFT_WATER)
    }
}
