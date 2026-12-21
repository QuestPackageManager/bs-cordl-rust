use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+OpenXRResultStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "OpenXRResultStatus", feature = "UnityEngine+XR+OpenXR+NativeTypes+OpenXRResultStatus")]
    struct OpenXRResultStatus {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus>,
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus>,
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult>,
        }
        fields {
            pub _statusCode_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus_StatusCode,
            pub _nativeStatusCode_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+NativeTypes+OpenXRResultStatus+StatusCode")]
            pub StatusCode = crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus_StatusCode;
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus) -> i32;
            inst fn Equals_OpenXRResultStatus0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus) -> bool = "Equals";
            inst fn Equals_XrResult1(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult) -> bool = "Equals";
            inst fn IsError() -> bool;
            inst fn IsSuccess() -> bool;
            inst fn IsUnqualifiedSuccess() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_OpenXRResultStatus_StatusCode0(statusCode: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus_StatusCode) = ".ctor";
            inst fn _ctor_OpenXRResultStatus_StatusCode_XrResult2(statusCode: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus_StatusCode, nativeStatusCode: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult) = ".ctor";
            inst fn _ctor_XrResult1(nativeStatusCode: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult) = ".ctor";
            inst fn get_nativeStatusCode() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            inst fn get_statusCode() -> crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus_StatusCode;
            static fn get_unqualifiedSuccess() -> crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus;
            static fn op_Implicit(status: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+OpenXRResultStatus+StatusCode")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "OpenXRResultStatus/StatusCode")]
    enum OpenXRResultStatus_StatusCode: i32 {
        PlatformError = -1i32,
        PlatformQualifiedSuccess = 1i32,
        ProviderNotStarted = -4i32,
        ProviderUninitialized = -3i32,
        UnknownError = -2i32,
        UnqualifiedSuccess = 0i32,
        Unsupported = -6i32,
        ValidationFailure = -5i32,
    }
}
