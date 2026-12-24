use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+AlignCameraToAnchor")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "AlignCameraToAnchor", feature = "Meta+XR+MultiplayerBlocks+Colocation+AlignCameraToAnchor")]
    class AlignCameraToAnchor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _CameraAlignmentAnchor_k__BackingField: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>,
        }
        methods {
            inst fn Align(anchorTransform: __il::Gc<crate::UnityEngine::Transform>);
            ctor fn New();
            inst fn RealignToAnchor();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_CameraAlignmentAnchor() -> __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>;
            inst fn set_CameraAlignmentAnchor(value: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>);
        }
    }
}
