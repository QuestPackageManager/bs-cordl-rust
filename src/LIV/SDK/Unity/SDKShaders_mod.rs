use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKShaders")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKShaders", feature = "LIV+SDK+Unity+SDKShaders")]
    class SDKShaders: __il::Il2CppObject {
        consts {
            LIV_CLIP_PLANE_COMPLEX_DEBUG_SHADER: &'static str = "Hidden/LIV_ClipPlaneComplexDebug";
            LIV_CLIP_PLANE_COMPLEX_SHADER: &'static str = "Hidden/LIV_ClipPlaneComplex";
            LIV_CLIP_PLANE_SIMPLE_DEBUG_SHADER: &'static str = "Hidden/LIV_ClipPlaneSimpleDebug";
            LIV_CLIP_PLANE_SIMPLE_SHADER: &'static str = "Hidden/LIV_ClipPlaneSimple";
            LIV_COMBINE_ALPHA_SHADER: &'static str = "Hidden/LIV_CombineAlpha";
            LIV_FORCE_FORWARD_RENDERING_SHADER: &'static str = "Hidden/LIV_ForceForwardRendering";
            LIV_MR_BACKGROUND_KEYWORD: &'static str = "LIV_MR_BACKGROUND";
            LIV_MR_FOREGROUND_KEYWORD: &'static str = "LIV_MR_FOREGROUND";
            LIV_MR_KEYWORD: &'static str = "LIV_MR";
            LIV_WRITE_OPAQUE_TO_ALPHA_SHADER: &'static str = "Hidden/LIV_WriteOpaqueToAlpha";
            LIV_WRITE_SHADER: &'static str = "Hidden/LIV_Write";
        }
        methods {
            static fn StartBackgroundRendering();
            static fn StartForegroundRendering();
            static fn StartRendering();
            static fn StopBackgroundRendering();
            static fn StopForegroundRendering();
            static fn StopRendering();
        }
    }
}
