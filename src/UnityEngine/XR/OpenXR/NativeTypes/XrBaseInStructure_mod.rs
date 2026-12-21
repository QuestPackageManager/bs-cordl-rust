use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrBaseInStructure")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrBaseInStructure", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrBaseInStructure")]
    struct XrBaseInStructure {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor_Il2CppObject0(_cordl_type: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType, next: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_XrStructureType1(_cordl_type: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType) = ".ctor";
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
            inst fn set_next(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
