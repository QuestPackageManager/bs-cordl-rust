use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrQuaternionf")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrQuaternionf", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrQuaternionf")]
    struct XrQuaternionf {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrQuaternionf>,
        }
        fields {
            pub X: f32,
            pub Y: f32,
            pub Z: f32,
            pub W: f32,
        }
        methods {
            inst fn AsQuaternion() -> crate::UnityEngine::Quaternion;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrQuaternionf0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrQuaternionf) -> bool = "Equals";
            static fn FromSessionSpaceCoordinates_Quaternion1(quaternion: crate::UnityEngine::Quaternion) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrQuaternionf = "FromSessionSpaceCoordinates";
            static fn FromSessionSpaceCoordinates_f32_f32_f32_f32_0(x: f32, y: f32, z: f32, w: f32) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrQuaternionf = "FromSessionSpaceCoordinates";
            virtual(2) fn GetHashCode() -> i32;
            inst fn ToSessionSpaceQuaternion() -> crate::UnityEngine::Quaternion;
            inst fn _ctor_Quaternion1(quaternion: crate::UnityEngine::Quaternion) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_0(x: f32, y: f32, z: f32, w: f32) = ".ctor";
        }
    }
}
