use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DBufferRenderPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DBufferRenderPass", feature = "UnityEngine+Rendering+Universal+DBufferRenderPass")]
    class DBufferRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_DrawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawDBufferSystem>,
            pub m_Settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_ShaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub m_DecalLayers: bool,
            pub dbufferHandles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DBufferRenderPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData;
        }
        methods {
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList, renderGraph: bool);
            inst fn InitPassData(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData>>);
            inst fn InitRendererListParams(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>) -> crate::UnityEngine::Rendering::RendererListParams;
            ctor fn New(dBufferClear: __il::Gc<crate::UnityEngine::Material>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>, drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawDBufferSystem>, decalLayers: bool);
            virtual(10) fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            static fn SetKeywords(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData>);
            inst fn _ctor(dBufferClear: __il::Gc<crate::UnityEngine::Material>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>, drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawDBufferSystem>, decalLayers: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DBufferRenderPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DBufferRenderPass/PassData", feature = "UnityEngine+Rendering+Universal+DBufferRenderPass+PassData")]
    class DBufferRenderPass_PassData: __il::Il2CppObject {
        fields {
            pub drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawDBufferSystem>,
            pub settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>,
            pub decalLayers: bool,
            pub dBufferDepth: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub dBufferColorHandles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
