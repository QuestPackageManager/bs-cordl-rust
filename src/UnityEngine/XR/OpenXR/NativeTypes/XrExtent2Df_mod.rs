use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrExtent2Df")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrExtent2Df", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrExtent2Df")]
    struct XrExtent2Df {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent2Df>,
        }
        fields {
            pub Width: f32,
            pub Height: f32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrExtent2Df0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent2Df) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(width: f32, height: f32) = ".ctor";
        }
    }
}
