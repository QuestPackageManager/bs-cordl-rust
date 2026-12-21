use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRPose")]
cordl_type! {
    #[il2cpp("", "OVRPose", feature = "OVRPose")]
    struct OVRPose {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub orientation: crate::UnityEngine::Quaternion,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn Inverse() -> crate::GlobalNamespace::OVRPose;
            inst fn Rotate180AlongX() -> crate::GlobalNamespace::OVRPose;
            inst fn ToPosef() -> crate::GlobalNamespace::OVRPlugin_Posef;
            inst fn ToPosef_Legacy() -> crate::GlobalNamespace::OVRPlugin_Posef;
            inst fn flipZ() -> crate::GlobalNamespace::OVRPose;
            static fn get_identity() -> crate::GlobalNamespace::OVRPose;
            static fn op_Equality(x: crate::GlobalNamespace::OVRPose, y: crate::GlobalNamespace::OVRPose) -> bool;
            static fn op_Inequality(x: crate::GlobalNamespace::OVRPose, y: crate::GlobalNamespace::OVRPose) -> bool;
            static fn op_Multiply(lhs: crate::GlobalNamespace::OVRPose, rhs: crate::GlobalNamespace::OVRPose) -> crate::GlobalNamespace::OVRPose;
        }
    }
}
