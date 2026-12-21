use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphParameters", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphParameters")]
    struct RenderGraphParameters {
        fields {
            pub executionName: __il::Gc<__il::Il2CppString>,
            pub executionId: crate::UnityEngine::EntityId,
            pub generateDebugData: bool,
            pub currentFrameIndex: i32,
            pub rendererListCulling: bool,
            pub scriptableRenderContext: crate::UnityEngine::Rendering::ScriptableRenderContext,
            pub commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub invalidContextForTesting: bool,
            pub renderTextureUVOriginStrategy: crate::UnityEngine::Rendering::RenderGraphModule::RenderTextureUVOriginStrategy,
        }
    }
}
