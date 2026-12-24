use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+SpatialAnchorSpawnerBuildingBlock")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "SpatialAnchorSpawnerBuildingBlock", feature = "Meta+XR+BuildingBlocks+SpatialAnchorSpawnerBuildingBlock")]
    class SpatialAnchorSpawnerBuildingBlock: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _anchorPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub _followHand: bool,
            pub _spatialAnchorCore: __il::Gc<crate::Meta::XR::BuildingBlocks::SpatialAnchorCoreBuildingBlock>,
            pub _cameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub _anchorPrefabTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _initialPosition: crate::UnityEngine::Vector3,
            pub _initialRotation: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn SpawnSpatialAnchor_1() = "SpawnSpatialAnchor";
            inst fn SpawnSpatialAnchor_Vector3_Quaternion0(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) = "SpawnSpatialAnchor";
            inst fn _ctor() = ".ctor";
            inst fn get_AnchorPrefab() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_FollowHand() -> bool;
            inst fn set_AnchorPrefab(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_FollowHand(value: bool);
        }
    }
}
