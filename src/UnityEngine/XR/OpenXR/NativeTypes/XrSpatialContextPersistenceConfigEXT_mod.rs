use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialContextPersistenceConfigEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialContextPersistenceConfigEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialContextPersistenceConfigEXT")]
    struct XrSpatialContextPersistenceConfigEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _persistenceContextCount_k__BackingField: u32,
            pub _persistenceContexts_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor_Il2CppObject_NativeArray_1_2(next: __il::Gc<__il::Il2CppObject>, persistenceContexts: crate::Unity::Collections::NativeArray_1<u64>) = ".ctor";
            inst fn _ctor_Il2CppObject_NativeArray_1_ReadOnly4(next: __il::Gc<__il::Il2CppObject>, persistenceContexts: crate::Unity::Collections::NativeArray_1_ReadOnly<u64>) = ".ctor";
            inst fn _ctor_Il2CppObject_u32_Il2CppObject0(next: __il::Gc<__il::Il2CppObject>, persistenceContextCount: u32, persistenceContexts: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_NativeArray_1_3(persistenceContexts: crate::Unity::Collections::NativeArray_1<u64>) = ".ctor";
            inst fn _ctor_NativeArray_1_ReadOnly5(persistenceContexts: crate::Unity::Collections::NativeArray_1_ReadOnly<u64>) = ".ctor";
            inst fn _ctor_u32_Il2CppObject1(persistenceContextCount: u32, persistenceContexts: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_persistenceContextCount() -> u32;
            inst fn get_persistenceContexts() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
