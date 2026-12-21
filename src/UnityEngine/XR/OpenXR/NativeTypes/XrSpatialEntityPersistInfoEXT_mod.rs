use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialEntityPersistInfoEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialEntityPersistInfoEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialEntityPersistInfoEXT")]
    struct XrSpatialEntityPersistInfoEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _spatialContext_k__BackingField: u64,
            pub _spatialEntityId_k__BackingField: u64,
        }
        methods {
            inst fn _ctor_Il2CppObject_u64_0(next: __il::Gc<__il::Il2CppObject>, spatialContext: u64, spatialEntityId: u64) = ".ctor";
            inst fn _ctor_u64_1(spatialContext: u64, spatialEntityId: u64) = ".ctor";
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_spatialContext() -> u64;
            inst fn get_spatialEntityId() -> u64;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
