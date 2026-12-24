use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+SpatialAnchorLocalStorageManagerBuildingBlock")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "SpatialAnchorLocalStorageManagerBuildingBlock", feature = "Meta+XR+BuildingBlocks+SpatialAnchorLocalStorageManagerBuildingBlock")]
    class SpatialAnchorLocalStorageManagerBuildingBlock: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _spatialAnchorCore: __il::Gc<crate::Meta::XR::BuildingBlocks::SpatialAnchorCoreBuildingBlock>,
        }
        consts {
            NumUuidsPlayerPref: &'static str = "numUuids";
        }
        methods {
            inst fn GetAnchorAnchorUuidFromLocalStorage(uuids: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Guid>>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RemoveAnchorFromLocalStorage(anchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
            inst fn Reset();
            inst fn SaveAnchorUuidToLocalStorage(anchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
