use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTracker")]
cordl_type! {
    #[il2cpp("", "OVRTracker", feature = "OVRTracker")]
    class OVRTracker: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTracker+Frustum")]
            pub Frustum = crate::GlobalNamespace::OVRTracker_Frustum;
        }
        methods {
            inst fn GetFrustum(tracker: i32) -> crate::GlobalNamespace::OVRTracker_Frustum;
            inst fn GetPose(tracker: i32) -> crate::GlobalNamespace::OVRPose;
            inst fn GetPoseValid(tracker: i32) -> bool;
            inst fn GetPresent(tracker: i32) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_count() -> i32;
            inst fn get_isEnabled() -> bool;
            inst fn get_isPositionTracked() -> bool;
            inst fn get_isPresent() -> bool;
            inst fn set_isEnabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRTracker+Frustum")]
cordl_type! {
    #[il2cpp("", "OVRTracker/Frustum", feature = "OVRTracker+Frustum")]
    struct OVRTracker_Frustum {
        fields {
            pub nearZ: f32,
            pub farZ: f32,
            pub fov: crate::UnityEngine::Vector2,
        }
    }
}
