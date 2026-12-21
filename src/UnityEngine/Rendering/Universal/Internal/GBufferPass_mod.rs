use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+GBufferPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "GBufferPass", feature = "UnityEngine+Rendering+Universal+Internal+GBufferPass")]
    class GBufferPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_DeferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_RenderStateBlock: crate::UnityEngine::Rendering::RenderStateBlock,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::GBufferPass_PassData>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+GBufferPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::GBufferPass_PassData;
        }
        methods {
            virtual(7) fn Configure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraTextureDescriptor: crate::UnityEngine::RenderTextureDescriptor);
            inst fn Dispose();
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::GBufferPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList, errorRendererList: crate::UnityEngine::Rendering::RendererList);
            inst fn InitRendererLists(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::GBufferPass_PassData>>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, useRenderGraph: bool);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32, deferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, cameraColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, cameraDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, setGlobalTextures: bool);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32, deferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+GBufferPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "GBufferPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+GBufferPass+PassData")]
    class GBufferPass_PassData: __il::Il2CppObject {
        fields {
            pub gbuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub depth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub deferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>,
            pub rendererListHdl: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub objectsWithErrorRendererListHdl: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub rendererList: crate::UnityEngine::Rendering::RendererList,
            pub objectsWithErrorRendererList: crate::UnityEngine::Rendering::RendererList,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
