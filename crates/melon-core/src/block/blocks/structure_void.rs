use melon_macros::melon_block;

use crate::block::BlockBehaviour;

#[melon_block("minecraft:structure_void")]
pub struct StructureVoidBlock;

impl BlockBehaviour for StructureVoidBlock {}
