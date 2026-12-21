use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrResultExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrResultExtensions", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrResultExtensions")]
    class XrResultExtensions: __il::Il2CppObject {
        methods {
            static fn IsError(xrResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult) -> bool;
            static fn IsSuccess(xrResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult) -> bool;
            static fn IsUnqualifiedSuccess(xrResult: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult) -> bool;
        }
    }
}
