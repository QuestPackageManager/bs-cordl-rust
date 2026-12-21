use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialComponentParentListEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialComponentParentListEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialComponentParentListEXT")]
    struct XrSpatialComponentParentListEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _parentCount_k__BackingField: u32,
            pub _parents_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor_Il2CppObject_NativeArray_1_2(next: __il::Gc<__il::Il2CppObject>, parents: crate::Unity::Collections::NativeArray_1<u64>) = ".ctor";
            inst fn _ctor_Il2CppObject_NativeArray_1_ReadOnly4(next: __il::Gc<__il::Il2CppObject>, parents: crate::Unity::Collections::NativeArray_1_ReadOnly<u64>) = ".ctor";
            inst fn _ctor_Il2CppObject_u32_Il2CppObject0(next: __il::Gc<__il::Il2CppObject>, parentCount: u32, parents: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_NativeArray_1_3(parents: crate::Unity::Collections::NativeArray_1<u64>) = ".ctor";
            inst fn _ctor_NativeArray_1_ReadOnly5(parents: crate::Unity::Collections::NativeArray_1_ReadOnly<u64>) = ".ctor";
            inst fn _ctor_u32_Il2CppObject1(parentCount: u32, parents: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_parentCount() -> u32;
            inst fn get_parents() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
