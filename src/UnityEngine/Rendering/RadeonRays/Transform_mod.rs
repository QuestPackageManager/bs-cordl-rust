use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+Transform")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "Transform", feature = "UnityEngine+Rendering+RadeonRays+Transform")]
    struct Transform {
        fields {
            pub row0: crate::Unity::Mathematics::float4,
            pub row1: crate::Unity::Mathematics::float4,
            pub row2: crate::Unity::Mathematics::float4,
        }
        methods {
            static fn Identity() -> crate::UnityEngine::Rendering::RadeonRays::Transform;
            inst fn Inverse() -> crate::UnityEngine::Rendering::RadeonRays::Transform;
            static fn Scale(scale: crate::Unity::Mathematics::float3) -> crate::UnityEngine::Rendering::RadeonRays::Transform;
            static fn TRS(translation: crate::Unity::Mathematics::float3, rotation: crate::Unity::Mathematics::float3, scale: crate::Unity::Mathematics::float3) -> crate::UnityEngine::Rendering::RadeonRays::Transform;
            static fn Translation(translation: crate::Unity::Mathematics::float3) -> crate::UnityEngine::Rendering::RadeonRays::Transform;
            inst fn _ctor(row0: crate::Unity::Mathematics::float4, row1: crate::Unity::Mathematics::float4, row2: crate::Unity::Mathematics::float4) = ".ctor";
        }
    }
}
