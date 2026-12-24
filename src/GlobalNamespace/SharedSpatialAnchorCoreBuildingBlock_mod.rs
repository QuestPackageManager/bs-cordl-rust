use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SharedSpatialAnchorCoreBuildingBlock")]
cordl_type! {
    #[il2cpp("", "SharedSpatialAnchorCoreBuildingBlock", feature = "SharedSpatialAnchorCoreBuildingBlock")]
    class SharedSpatialAnchorCoreBuildingBlock: crate::Meta::XR::BuildingBlocks::BuildingBlock, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
