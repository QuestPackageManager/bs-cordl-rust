use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingDebugShaderVariables")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingDebugShaderVariables", feature = "UnityEngine+Rendering+OcclusionCullingDebugShaderVariables")]
    struct OcclusionCullingDebugShaderVariables {
        fields {
            pub _DepthSizeInOccluderPixels: crate::UnityEngine::Vector4,
            pub _OccluderMipBounds: crate::UnityEngine::Rendering::OcclusionCullingDebugShaderVariables___OccluderMipBounds_e__FixedBuffer,
            pub _OccluderMipLayoutSizeX: u32,
            pub _OccluderMipLayoutSizeY: u32,
            pub _OcclusionCullingDebugPad0: u32,
            pub _OcclusionCullingDebugPad1: u32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingDebugShaderVariables+__OccluderMipBounds_e__FixedBuffer")]
            pub __OccluderMipBounds_e__FixedBuffer = crate::UnityEngine::Rendering::OcclusionCullingDebugShaderVariables___OccluderMipBounds_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingDebugShaderVariables+__OccluderMipBounds_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingDebugShaderVariables/<_OccluderMipBounds>e__FixedBuffer", feature = "UnityEngine+Rendering+OcclusionCullingDebugShaderVariables+__OccluderMipBounds_e__FixedBuffer")]
    struct OcclusionCullingDebugShaderVariables___OccluderMipBounds_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u32,
            __cordl_padding: crate::__cordl::Padding<124, u8>,
        }
    }
}
