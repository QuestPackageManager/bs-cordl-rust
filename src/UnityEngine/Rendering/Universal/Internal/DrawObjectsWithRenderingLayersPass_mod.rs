use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DrawObjectsWithRenderingLayersPass"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DrawObjectsWithRenderingLayersPass", feature = "UnityEngine+Rendering+Universal+Internal+DrawObjectsWithRenderingLayersPass")]
    class DrawObjectsWithRenderingLayersPass: crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsPass {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DrawObjectsWithRenderingLayersPass+RenderingLayersPassData")]
            pub RenderingLayersPassData = crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsWithRenderingLayersPass_RenderingLayersPassData;
        }
        methods {
            ctor fn New(profilerTag: crate::UnityEngine::Rendering::Universal::URPProfileId, opaque: bool, evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, colorTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, renderingLayersTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, depthTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, mainShadowsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, additionalShadowsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, maskSize: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize, batchLayerMask: u32);
            inst fn _ctor(profilerTag: crate::UnityEngine::Rendering::Universal::URPProfileId, opaque: bool, evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DrawObjectsWithRenderingLayersPass+RenderingLayersPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DrawObjectsWithRenderingLayersPass/RenderingLayersPassData", feature = "UnityEngine+Rendering+Universal+Internal+DrawObjectsWithRenderingLayersPass+RenderingLayersPassData")]
    class DrawObjectsWithRenderingLayersPass_RenderingLayersPassData: __il::Il2CppObject {
        fields {
            pub basePassData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsPass_PassData>,
            pub maskSize: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
