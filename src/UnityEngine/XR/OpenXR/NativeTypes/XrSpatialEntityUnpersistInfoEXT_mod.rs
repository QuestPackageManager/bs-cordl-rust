use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialEntityUnpersistInfoEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialEntityUnpersistInfoEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialEntityUnpersistInfoEXT")]
    struct XrSpatialEntityUnpersistInfoEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _persistUuid_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid,
        }
        methods {
            inst fn _ctor_Il2CppObject_XrUuid0(next: __il::Gc<__il::Il2CppObject>, persistUuid: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid) = ".ctor";
            inst fn _ctor_XrUuid1(persistUuid: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid) = ".ctor";
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_persistUuid() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
