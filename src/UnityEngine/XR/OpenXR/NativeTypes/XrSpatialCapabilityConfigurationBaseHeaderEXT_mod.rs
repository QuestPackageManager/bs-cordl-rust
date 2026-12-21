use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationBaseHeaderEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialCapabilityConfigurationBaseHeaderEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationBaseHeaderEXT")]
    struct XrSpatialCapabilityConfigurationBaseHeaderEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _capability_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
            pub _enabledComponentCount_k__BackingField: u32,
            pub _enabledComponents_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor_Il2CppObject_XrSpatialCapabilityEXT_NativeArray_1_2(_cordl_type: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType, next: __il::Gc<__il::Il2CppObject>, capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT, enabledComponents: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>) = ".ctor";
            inst fn _ctor_Il2CppObject_XrSpatialCapabilityEXT_u32_Il2CppObject0(_cordl_type: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType, next: __il::Gc<__il::Il2CppObject>, capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT, enabledComponentCount: u32, enabledComponents: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_XrSpatialCapabilityEXT_NativeArray_1_3(_cordl_type: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType, capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT, enabledComponents: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>) = ".ctor";
            inst fn _ctor_XrSpatialCapabilityEXT_u32_Il2CppObject1(_cordl_type: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType, capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT, enabledComponentCount: u32, enabledComponents: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_capability() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT;
            inst fn get_enabledComponentCount() -> u32;
            inst fn get_enabledComponents() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
