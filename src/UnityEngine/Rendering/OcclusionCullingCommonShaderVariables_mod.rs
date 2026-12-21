use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommonShaderVariables")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommonShaderVariables", feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables")]
    struct OcclusionCullingCommonShaderVariables {
        fields {
            pub _OccluderMipBounds: crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___OccluderMipBounds_e__FixedBuffer,
            pub _ViewProjMatrix: crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___ViewProjMatrix_e__FixedBuffer,
            pub _ViewOriginWorldSpace: crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___ViewOriginWorldSpace_e__FixedBuffer,
            pub _FacingDirWorldSpace: crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___FacingDirWorldSpace_e__FixedBuffer,
            pub _RadialDirWorldSpace: crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___RadialDirWorldSpace_e__FixedBuffer,
            pub _DepthSizeInOccluderPixels: crate::UnityEngine::Vector4,
            pub _OccluderDepthPyramidSize: crate::UnityEngine::Vector4,
            pub _OccluderMipLayoutSizeX: u32,
            pub _OccluderMipLayoutSizeY: u32,
            pub _OcclusionTestDebugFlags: u32,
            pub _OcclusionCullingCommonPad0: u32,
            pub _OcclusionTestCount: i32,
            pub _OccluderSubviewIndices: i32,
            pub _CullingSplitIndices: i32,
            pub _CullingSplitMask: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__FacingDirWorldSpace_e__FixedBuffer")]
            pub __FacingDirWorldSpace_e__FixedBuffer = crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___FacingDirWorldSpace_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__OccluderMipBounds_e__FixedBuffer")]
            pub __OccluderMipBounds_e__FixedBuffer = crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___OccluderMipBounds_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__RadialDirWorldSpace_e__FixedBuffer")]
            pub __RadialDirWorldSpace_e__FixedBuffer = crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___RadialDirWorldSpace_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__ViewOriginWorldSpace_e__FixedBuffer")]
            pub __ViewOriginWorldSpace_e__FixedBuffer = crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___ViewOriginWorldSpace_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__ViewProjMatrix_e__FixedBuffer")]
            pub __ViewProjMatrix_e__FixedBuffer = crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables___ViewProjMatrix_e__FixedBuffer;
        }
        methods {
            inst fn _ctor(occluderCtx: __il::ByRef<crate::UnityEngine::Rendering::OccluderContext>, subviewSettings: __il::ByRef<crate::UnityEngine::Rendering::InstanceOcclusionTestSubviewSettings>, occlusionOverlayCountVisible: bool, overrideOcclusionTestToAlwaysPass: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__FacingDirWorldSpace_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommonShaderVariables/<_FacingDirWorldSpace>e__FixedBuffer", feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__FacingDirWorldSpace_e__FixedBuffer")]
    struct OcclusionCullingCommonShaderVariables___FacingDirWorldSpace_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<92, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__OccluderMipBounds_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommonShaderVariables/<_OccluderMipBounds>e__FixedBuffer", feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__OccluderMipBounds_e__FixedBuffer")]
    struct OcclusionCullingCommonShaderVariables___OccluderMipBounds_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u32,
            __cordl_padding: crate::__cordl::Padding<124, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__RadialDirWorldSpace_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommonShaderVariables/<_RadialDirWorldSpace>e__FixedBuffer", feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__RadialDirWorldSpace_e__FixedBuffer")]
    struct OcclusionCullingCommonShaderVariables___RadialDirWorldSpace_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<92, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__ViewOriginWorldSpace_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommonShaderVariables/<_ViewOriginWorldSpace>e__FixedBuffer", feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__ViewOriginWorldSpace_e__FixedBuffer")]
    struct OcclusionCullingCommonShaderVariables___ViewOriginWorldSpace_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<92, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__ViewProjMatrix_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommonShaderVariables/<_ViewProjMatrix>e__FixedBuffer", feature = "UnityEngine+Rendering+OcclusionCullingCommonShaderVariables+__ViewProjMatrix_e__FixedBuffer")]
    struct OcclusionCullingCommonShaderVariables___ViewProjMatrix_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<380, u8>,
        }
    }
}
