use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderTargetInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderTargetInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderTargetInfo")]
    struct RenderTargetInfo {
        fields {
            pub width: i32,
            pub height: i32,
            pub volumeDepth: i32,
            pub msaaSamples: i32,
            pub format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub bindMS: bool,
        }
    }
}
