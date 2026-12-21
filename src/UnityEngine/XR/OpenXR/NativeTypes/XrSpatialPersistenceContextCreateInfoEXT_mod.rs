use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialPersistenceContextCreateInfoEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialPersistenceContextCreateInfoEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialPersistenceContextCreateInfoEXT")]
    struct XrSpatialPersistenceContextCreateInfoEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _scope_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT,
        }
        methods {
            inst fn _ctor_Il2CppObject_XrSpatialPersistenceScopeEXT0(next: __il::Gc<__il::Il2CppObject>, scope: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT) = ".ctor";
            inst fn _ctor_XrSpatialPersistenceScopeEXT1(scope: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT) = ".ctor";
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_scope() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
