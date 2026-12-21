use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalGBufferRenderPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalGBufferRenderPass", feature = "UnityEngine+Rendering+Universal+DecalGBufferRenderPass")]
    class DecalGBufferRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_ShaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub m_DrawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawGBufferSystem>,
            pub m_Settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>,
            pub m_DeferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>,
            pub m_GbufferAttachments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub m_DecalLayers: bool,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalGBufferRenderPass_PassData>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalGBufferRenderPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::DecalGBufferRenderPass_PassData;
        }
        methods {
            virtual(7) fn Configure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraTextureDescriptor: crate::UnityEngine::RenderTextureDescriptor);
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalGBufferRenderPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList);
            inst fn InitPassData(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalGBufferRenderPass_PassData>>);
            ctor fn New(settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>, drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawGBufferSystem>, decalLayers: bool);
            virtual(8) fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn Setup(deferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>);
            inst fn _ctor(settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>, drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawGBufferSystem>, decalLayers: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalGBufferRenderPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalGBufferRenderPass/PassData", feature = "UnityEngine+Rendering+Universal+DecalGBufferRenderPass+PassData")]
    class DecalGBufferRenderPass_PassData: __il::Il2CppObject {
        fields {
            pub drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawGBufferSystem>,
            pub settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>,
            pub decalLayers: bool,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
