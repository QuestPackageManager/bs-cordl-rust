use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialFilterTrackingStateEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialFilterTrackingStateEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialFilterTrackingStateEXT")]
    struct XrSpatialFilterTrackingStateEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _trackingState_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityTrackingStateEXT,
        }
        methods {
            inst fn _ctor_Il2CppObject_XrSpatialEntityTrackingStateEXT0(next: __il::Gc<__il::Il2CppObject>, trackingState: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityTrackingStateEXT) = ".ctor";
            inst fn _ctor_XrSpatialEntityTrackingStateEXT1(trackingState: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityTrackingStateEXT) = ".ctor";
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_trackingState() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityTrackingStateEXT;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
