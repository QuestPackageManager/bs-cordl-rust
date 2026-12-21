use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingDebugOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingDebugOutput", feature = "UnityEngine+Rendering+OcclusionCullingDebugOutput")]
    struct OcclusionCullingDebugOutput {
        fields {
            pub occluderDepthPyramid: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub occlusionDebugOverlay: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub cb: crate::UnityEngine::Rendering::OcclusionCullingDebugShaderVariables,
        }
    }
}
