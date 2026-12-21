use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialBufferEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialBufferEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialBufferEXT")]
    struct XrSpatialBufferEXT {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferEXT>,
        }
        fields {
            pub _bufferId_k__BackingField: u64,
            pub _bufferType_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferTypeEXT,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrSpatialBufferEXT0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferEXT) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(bufferId: u64, bufferType: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferTypeEXT) = ".ctor";
            inst fn get_bufferId() -> u64;
            inst fn get_bufferType() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferTypeEXT;
        }
    }
}
