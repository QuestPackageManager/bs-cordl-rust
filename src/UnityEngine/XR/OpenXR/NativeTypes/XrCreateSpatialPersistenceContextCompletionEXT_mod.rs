use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrCreateSpatialPersistenceContextCompletionEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrCreateSpatialPersistenceContextCompletionEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrCreateSpatialPersistenceContextCompletionEXT")]
    struct XrCreateSpatialPersistenceContextCompletionEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _futureResult_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
            pub _createResult_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT,
            pub _persistenceContext_k__BackingField: u64,
        }
        methods {
            inst fn _ctor_Il2CppObject_XrResult_XrSpatialPersistenceContextResultEXT_u64_0(next: __il::Gc<__il::Il2CppObject>, futureResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, createResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT, persistenceContext: u64) = ".ctor";
            inst fn _ctor_XrResult_XrSpatialPersistenceContextResultEXT_u64_1(futureResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, createResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT, persistenceContext: u64) = ".ctor";
            inst fn get_createResult() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT;
            static fn get_defaultValue() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialPersistenceContextCompletionEXT;
            inst fn get_futureResult() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_persistenceContext() -> u64;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
            inst fn set_createResult(value: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT);
            inst fn set_futureResult(value: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult);
            inst fn set_next(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_persistenceContext(value: u64);
        }
    }
}
