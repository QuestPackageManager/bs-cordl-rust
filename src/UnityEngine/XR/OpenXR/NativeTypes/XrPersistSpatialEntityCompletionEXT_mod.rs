use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrPersistSpatialEntityCompletionEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrPersistSpatialEntityCompletionEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrPersistSpatialEntityCompletionEXT")]
    struct XrPersistSpatialEntityCompletionEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _futureResult_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
            pub _persistResult_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT,
            pub _persistUuid_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid,
        }
        methods {
            inst fn _ctor_Il2CppObject_XrResult_XrSpatialPersistenceContextResultEXT_XrUuid0(next: __il::Gc<__il::Il2CppObject>, futureResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, persistResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT, persistUuid: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid) = ".ctor";
            inst fn _ctor_XrResult_XrSpatialPersistenceContextResultEXT_XrUuid1(futureResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, persistResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT, persistUuid: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid) = ".ctor";
            static fn get_defaultValue() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrPersistSpatialEntityCompletionEXT;
            inst fn get_futureResult() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_persistResult() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT;
            inst fn get_persistUuid() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
            inst fn set_futureResult(value: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult);
            inst fn set_next(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_persistResult(value: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT);
            inst fn set_persistUuid(value: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid);
        }
    }
}
