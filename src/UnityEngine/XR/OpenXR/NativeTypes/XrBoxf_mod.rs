use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrBoxf")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrBoxf", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrBoxf")]
    struct XrBoxf {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrBoxf>,
        }
        fields {
            pub _center_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef,
            pub _extents_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent3Df,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrBoxf0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrBoxf) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(center: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef, extents: crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent3Df) = ".ctor";
            inst fn get_center() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef;
            inst fn get_extents() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent3Df;
        }
    }
}
