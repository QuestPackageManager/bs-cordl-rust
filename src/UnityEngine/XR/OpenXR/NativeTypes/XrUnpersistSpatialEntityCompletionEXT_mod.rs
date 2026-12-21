use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrUnpersistSpatialEntityCompletionEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrUnpersistSpatialEntityCompletionEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrUnpersistSpatialEntityCompletionEXT")]
    struct XrUnpersistSpatialEntityCompletionEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _futureResult_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
            pub _unpersistResult_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT,
        }
        methods {
            inst fn _ctor_Il2CppObject_XrResult_XrSpatialPersistenceContextResultEXT0(next: __il::Gc<__il::Il2CppObject>, futureResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, unpersistResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT) = ".ctor";
            inst fn _ctor_XrResult_XrSpatialPersistenceContextResultEXT1(futureResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, unpersistResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT) = ".ctor";
            static fn get_defaultValue() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrUnpersistSpatialEntityCompletionEXT;
            inst fn get_futureResult() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
            inst fn get_unpersistResult() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT;
            inst fn set_futureResult(value: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult);
            inst fn set_next(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_unpersistResult(value: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT);
        }
    }
}
