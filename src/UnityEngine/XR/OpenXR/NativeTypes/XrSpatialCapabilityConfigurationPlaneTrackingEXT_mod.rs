use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationPlaneTrackingEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialCapabilityConfigurationPlaneTrackingEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationPlaneTrackingEXT")]
    struct XrSpatialCapabilityConfigurationPlaneTrackingEXT {
        implements {
            crate::UnityEngine::XR::OpenXR::NativeTypes::ISpatialCapabilityConfiguration,
        }
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _capability_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
            pub _enabledComponentCount_k__BackingField: u32,
            pub _enabledComponents_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor_Il2CppObject_NativeArray_1_2(next: __il::Gc<__il::Il2CppObject>, enabledComponents: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>) = ".ctor";
            inst fn _ctor_Il2CppObject_NativeArray_1_ReadOnly4(next: __il::Gc<__il::Il2CppObject>, enabledComponents: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>) = ".ctor";
            inst fn _ctor_Il2CppObject_u32_Il2CppObject0(next: __il::Gc<__il::Il2CppObject>, enabledComponentCount: u32, enabledComponents: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_NativeArray_1_3(enabledComponents: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>) = ".ctor";
            inst fn _ctor_NativeArray_1_ReadOnly5(enabledComponents: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>) = ".ctor";
            inst fn _ctor_u32_Il2CppObject1(enabledComponentCount: u32, enabledComponents: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_capability() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT;
            inst fn get_enabledComponentCount() -> u32;
            inst fn get_enabledComponents() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
