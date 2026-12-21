use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrExtent3Df")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrExtent3Df", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrExtent3Df")]
    struct XrExtent3Df {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent3Df>,
        }
        fields {
            pub _width_k__BackingField: f32,
            pub _height_k__BackingField: f32,
            pub _depth_k__BackingField: f32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrExtent3Df0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrExtent3Df) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(width: f32, height: f32, depth: f32) = ".ctor";
            inst fn get_depth() -> f32;
            inst fn get_height() -> f32;
            inst fn get_width() -> f32;
        }
    }
}
