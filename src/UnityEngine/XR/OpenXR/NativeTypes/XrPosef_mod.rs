use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrPosef")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrPosef", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrPosef")]
    struct XrPosef {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef>,
        }
        fields {
            pub Orientation: crate::UnityEngine::XR::OpenXR::NativeTypes::XrQuaternionf,
            pub Position: crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrPosef0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef) -> bool = "Equals";
            static fn FromSessionSpaceCoordinates_Pose1(pose: crate::UnityEngine::Pose) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef = "FromSessionSpaceCoordinates";
            static fn FromSessionSpaceCoordinates_Vector3_Quaternion0(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef = "FromSessionSpaceCoordinates";
            virtual(2) fn GetHashCode() -> i32;
            inst fn ToSessionSpacePose() -> crate::UnityEngine::Pose;
            inst fn _ctor_Pose1(pose: crate::UnityEngine::Pose) = ".ctor";
            inst fn _ctor_Vector3_Quaternion0(vec3: crate::UnityEngine::Vector3, quaternion: crate::UnityEngine::Quaternion) = ".ctor";
        }
    }
}
