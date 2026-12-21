use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialMarkerSizeEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialMarkerSizeEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialMarkerSizeEXT")]
    struct XrSpatialMarkerSizeEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _markerSideLength_k__BackingField: f32,
        }
        methods {
            inst fn _ctor_Il2CppObject_f32_0(next: __il::Gc<__il::Il2CppObject>, markerSideLength: f32) = ".ctor";
            inst fn _ctor_f32_1(markerSideLength: f32) = ".ctor";
            inst fn get_markerSideLength() -> f32;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
