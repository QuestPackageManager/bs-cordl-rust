use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrVector3f")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrVector3f", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrVector3f")]
    struct XrVector3f {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f>,
        }
        fields {
            pub X: f32,
            pub Y: f32,
            pub Z: f32,
        }
        methods {
            inst fn AsVector3() -> crate::UnityEngine::Vector3;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrVector3f0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f) -> bool = "Equals";
            static fn FromSessionSpaceCoordinates_Vector3_1(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f = "FromSessionSpaceCoordinates";
            static fn FromSessionSpaceCoordinates_f32_f32_f32_0(x: f32, y: f32, z: f32) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f = "FromSessionSpaceCoordinates";
            virtual(2) fn GetHashCode() -> i32;
            inst fn ToSessionSpaceVector3() -> crate::UnityEngine::Vector3;
            inst fn _ctor_Vector3_1(value: crate::UnityEngine::Vector3) = ".ctor";
            inst fn _ctor_f32_f32_f32_0(x: f32, y: f32, z: f32) = ".ctor";
        }
    }
}
