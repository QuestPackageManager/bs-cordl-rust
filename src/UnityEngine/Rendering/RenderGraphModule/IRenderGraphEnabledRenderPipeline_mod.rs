use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IRenderGraphEnabledRenderPipeline"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IRenderGraphEnabledRenderPipeline", feature = "UnityEngine+Rendering+RenderGraphModule+IRenderGraphEnabledRenderPipeline")]
    interface IRenderGraphEnabledRenderPipeline, contract = IRenderGraphEnabledRenderPipeline_Methods {
        methods {
            virtual(0) fn get_isImmediateModeSupported() -> bool;
        }
    }
}
