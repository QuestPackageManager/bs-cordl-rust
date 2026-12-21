use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DepthOnlyPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DepthOnlyPass", feature = "UnityEngine+Rendering+Universal+Internal+DepthOnlyPass")]
    class DepthOnlyPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub _destination_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub _shaderTagId_k__BackingField: crate::UnityEngine::Rendering::ShaderTagId,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DepthOnlyPass_PassData>,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DepthOnlyPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::DepthOnlyPass_PassData;
        }
        methods {
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, rendererList: crate::UnityEngine::Rendering::RendererList);
            inst fn InitRendererListParams(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>) -> crate::UnityEngine::Rendering::RendererListParams;
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask);
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, cameraDepthTexture: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, batchLayerMask: u32, setGlobalDepth: bool);
            inst fn Setup(baseDescriptor: crate::UnityEngine::RenderTextureDescriptor, depthAttachmentHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask) = ".ctor";
            inst fn get_destination() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_shaderTagId() -> crate::UnityEngine::Rendering::ShaderTagId;
            inst fn set_destination(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_shaderTagId(value: crate::UnityEngine::Rendering::ShaderTagId);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DepthOnlyPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DepthOnlyPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+DepthOnlyPass+PassData")]
    class DepthOnlyPass_PassData: __il::Il2CppObject {
        fields {
            pub rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
