use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialPersistenceContextResultEXTExtensions"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialPersistenceContextResultEXTExtensions", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialPersistenceContextResultEXTExtensions")]
    class XrSpatialPersistenceContextResultEXTExtensions: __il::Il2CppObject {
        methods {
            static fn IsError(result: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT) -> bool;
            static fn IsSuccess(result: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextResultEXT) -> bool;
        }
    }
}
