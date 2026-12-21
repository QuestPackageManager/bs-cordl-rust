use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrFutureCompletionBaseHeaderEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrFutureCompletionBaseHeaderEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrFutureCompletionBaseHeaderEXT")]
    struct XrFutureCompletionBaseHeaderEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _futureResult_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
        }
        methods {
            inst fn _ctor_Il2CppObject_XrResult0(_cordl_type: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType, next: __il::Gc<__il::Il2CppObject>, futureResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult) = ".ctor";
            inst fn _ctor_XrResult1(_cordl_type: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType, futureResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult) = ".ctor";
            inst fn get_futureResult() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}
