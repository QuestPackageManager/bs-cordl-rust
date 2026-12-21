use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialMarkerStaticOptimizationEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialMarkerStaticOptimizationEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialMarkerStaticOptimizationEXT")]
    struct XrSpatialMarkerStaticOptimizationEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _optimizeForStaticMarker_k__BackingField: u32,
        }
        methods {
            inst fn _ctor_Il2CppObject__cordl_bool0(next: __il::Gc<__il::Il2CppObject>, optimizeForStaticMarker: bool) = ".ctor";
            inst fn _ctor__cordl_bool1(optimizeForStaticMarker: bool) = ".ctor";
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_optimizeForStaticMarker() -> u32;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
