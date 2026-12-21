use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DepthNormalOnlyPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DepthNormalOnlyPass", feature = "UnityEngine+Rendering+Universal+Internal+DepthNormalOnlyPass")]
    class DepthNormalOnlyPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub _shaderTagIds_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub _depthHandle_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub _normalHandle_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub _renderingLayersHandle_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub _enableRenderingLayers_k__BackingField: bool,
            pub _renderingLayersMaskSize_k__BackingField: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DepthNormalOnlyPass_PassData>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DepthNormalOnlyPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::DepthNormalOnlyPass_PassData;
        }
        methods {
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DepthNormalOnlyPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList);
            static fn GetGraphicsFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn InitRendererListParams(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>) -> crate::UnityEngine::Rendering::RendererListParams;
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask);
            virtual(8) fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, cameraNormalsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, cameraDepthTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, renderingLayersTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, batchLayerMask: u32, setGlobalDepth: bool, setGlobalTextures: bool);
            inst fn Setup_RTHandle1(depthHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, normalHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, decalLayerHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "Setup";
            inst fn Setup_RTHandle_RTHandle0(depthHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, normalHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "Setup";
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask) = ".ctor";
            inst fn get_depthHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_enableRenderingLayers() -> bool;
            inst fn get_normalHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_renderingLayersHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_renderingLayersMaskSize() -> crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize;
            inst fn get_shaderTagIds() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>;
            inst fn set_depthHandle(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_enableRenderingLayers(value: bool);
            inst fn set_normalHandle(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_renderingLayersHandle(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_renderingLayersMaskSize(value: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize);
            inst fn set_shaderTagIds(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DepthNormalOnlyPass+PassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DepthNormalOnlyPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+DepthNormalOnlyPass+PassData")]
    class DepthNormalOnlyPass_PassData: __il::Il2CppObject {
        fields {
            pub cameraDepthTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraNormalsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub enableRenderingLayers: bool,
            pub maskSize: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize,
            pub rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
