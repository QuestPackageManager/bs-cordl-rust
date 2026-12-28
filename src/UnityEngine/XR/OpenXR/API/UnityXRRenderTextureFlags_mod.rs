use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+API+UnityXRRenderTextureFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.API", "UnityXRRenderTextureFlags")]
    enum UnityXRRenderTextureFlags: i32 {
        kUnityXRRenderTextureFlagsUVDirectionTopToBottom = 1i32,
        kUnityXRRenderTextureFlagsMultisampleAutoResolve = 2i32,
        kUnityXRRenderTextureFlagsLockedWidthHeight = 4i32,
        kUnityXRRenderTextureFlagsWriteOnly = 8i32,
        kUnityXRRenderTextureFlagsSRGB = 16i32,
        kUnityXRRenderTextureFlagsOptimizeBufferDiscards = 32i32,
        kUnityXRRenderTextureFlagsMotionVectorTexture = 64i32,
        kUnityXRRenderTextureFlagsFoveationOffset = 128i32,
        kUnityXRRenderTextureFlagsViewportAsRenderArea = 256i32,
        kUnityXRRenderTextureFlagsHDR = 512i32,
    }
}
