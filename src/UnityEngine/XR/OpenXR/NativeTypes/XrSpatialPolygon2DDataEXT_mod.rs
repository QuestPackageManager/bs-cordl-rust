use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialPolygon2DDataEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialPolygon2DDataEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialPolygon2DDataEXT")]
    struct XrSpatialPolygon2DDataEXT {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPolygon2DDataEXT>,
        }
        fields {
            pub _origin_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef,
            pub _vertexBuffer_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferEXT,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrSpatialPolygon2DDataEXT0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPolygon2DDataEXT) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(origin: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef, vertexBuffer: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferEXT) = ".ctor";
            inst fn get_origin() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef;
            inst fn get_vertexBuffer() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferEXT;
        }
    }
}
