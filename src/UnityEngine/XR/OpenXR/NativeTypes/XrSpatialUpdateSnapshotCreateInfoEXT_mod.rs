use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialUpdateSnapshotCreateInfoEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialUpdateSnapshotCreateInfoEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialUpdateSnapshotCreateInfoEXT")]
    struct XrSpatialUpdateSnapshotCreateInfoEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _entityCount_k__BackingField: u32,
            pub _entities_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _componentTypeCount_k__BackingField: u32,
            pub _componentTypes_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _baseSpace_k__BackingField: u64,
            pub _time_k__BackingField: i64,
        }
        methods {
            inst fn _ctor_Il2CppObject_u32_Il2CppObject_u32_Il2CppObject_u64_i64_0(next: __il::Gc<__il::Il2CppObject>, entityCount: u32, entities: __il::Gc<__il::Il2CppObject>, componentTypeCount: u32, componentTypes: __il::Gc<__il::Il2CppObject>, baseSpace: u64, _cordl_time: i64) = ".ctor";
            inst fn _ctor_u32_Il2CppObject_u32_Il2CppObject_u64_i64_1(entityCount: u32, entities: __il::Gc<__il::Il2CppObject>, componentTypeCount: u32, componentTypes: __il::Gc<__il::Il2CppObject>, baseSpace: u64, _cordl_time: i64) = ".ctor";
            inst fn get_baseSpace() -> u64;
            inst fn get_componentTypeCount() -> u32;
            inst fn get_componentTypes() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_entities() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_entityCount() -> u32;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_time() -> i64;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
