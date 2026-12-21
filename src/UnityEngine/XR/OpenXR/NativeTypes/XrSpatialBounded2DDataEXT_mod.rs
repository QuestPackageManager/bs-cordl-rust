use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialBounded2DDataEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialBounded2DDataEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialBounded2DDataEXT")]
    struct XrSpatialBounded2DDataEXT {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBounded2DDataEXT>,
        }
        fields {
            pub _center_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef,
            pub _extents_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent2Df,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrSpatialBounded2DDataEXT0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBounded2DDataEXT) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(center: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef, extents: crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent2Df) = ".ctor";
            inst fn get_center() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef;
            inst fn get_extents() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent2Df;
        }
    }
}
