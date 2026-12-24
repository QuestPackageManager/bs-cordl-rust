use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+SpatialAnchorLoaderBuildingBlock")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "SpatialAnchorLoaderBuildingBlock", feature = "Meta+XR+BuildingBlocks+SpatialAnchorLoaderBuildingBlock")]
    class SpatialAnchorLoaderBuildingBlock: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _spatialAnchorCore: __il::Gc<crate::Meta::XR::BuildingBlocks::SpatialAnchorCoreBuildingBlock>,
            pub _spatialAnchorSpawner: __il::Gc<crate::Meta::XR::BuildingBlocks::SpatialAnchorSpawnerBuildingBlock>,
        }
        methods {
            inst fn Awake();
            virtual(5) fn LoadAnchorsFromDefaultLocalStorage();
            virtual(4) fn LoadAndInstantiateAnchors(uuids: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Guid>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
