use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialMarkerDataEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialMarkerDataEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialMarkerDataEXT")]
    struct XrSpatialMarkerDataEXT {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerDataEXT>,
        }
        fields {
            pub _capability_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
            pub _markerId_k__BackingField: u32,
            pub _data_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferEXT,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrSpatialMarkerDataEXT0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerDataEXT) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT, markerId: u32, data: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferEXT) = ".ctor";
            inst fn get_capability() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT;
            inst fn get_data() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferEXT;
            inst fn get_markerId() -> u32;
        }
    }
}
