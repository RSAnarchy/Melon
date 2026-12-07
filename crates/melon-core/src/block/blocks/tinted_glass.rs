use melon_macros::melon_block;

use crate::block::BlockBehaviour;

#[melon_block("minecraft:tinted_glass")]
pub struct TintedGlassBlock;

impl BlockBehaviour for TintedGlassBlock {}
