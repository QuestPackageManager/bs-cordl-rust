use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialCapabilityConfigurationAprilTagEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT")]
    struct XrSpatialCapabilityConfigurationAprilTagEXT {
        implements {
            crate::UnityEngine::XR::OpenXR::NativeTypes::ISpatialCapabilityConfiguration,
        }
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _capability_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
            pub _enabledComponentCount_k__BackingField: u32,
            pub _enabledComponents_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _aprilDict_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
        }
        methods {
            inst fn _ctor_Il2CppObject_NativeArray_1_ReadOnly_XrSpatialMarkerAprilTagDictEXT4(next: __il::Gc<__il::Il2CppObject>, enabledComponents: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>, aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT) = ".ctor";
            inst fn _ctor_Il2CppObject_NativeArray_1_XrSpatialMarkerAprilTagDictEXT2(next: __il::Gc<__il::Il2CppObject>, enabledComponents: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>, aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT) = ".ctor";
            inst fn _ctor_Il2CppObject_u32_Il2CppObject_XrSpatialMarkerAprilTagDictEXT0(next: __il::Gc<__il::Il2CppObject>, enabledComponentCount: u32, enabledComponents: __il::Gc<__il::Il2CppObject>, aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT) = ".ctor";
            inst fn _ctor_NativeArray_1_ReadOnly_XrSpatialMarkerAprilTagDictEXT5(enabledComponents: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>, aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT) = ".ctor";
            inst fn _ctor_NativeArray_1_XrSpatialMarkerAprilTagDictEXT3(enabledComponents: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT>, aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT) = ".ctor";
            inst fn _ctor_u32_Il2CppObject_XrSpatialMarkerAprilTagDictEXT1(enabledComponentCount: u32, enabledComponents: __il::Gc<__il::Il2CppObject>, aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT) = ".ctor";
            inst fn get_aprilDict() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT;
            inst fn get_capability() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT;
            inst fn get_enabledComponentCount() -> u32;
            inst fn get_enabledComponents() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
