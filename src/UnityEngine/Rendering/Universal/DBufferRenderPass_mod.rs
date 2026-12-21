use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DBufferRenderPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DBufferRenderPass", feature = "UnityEngine+Rendering+Universal+DBufferRenderPass")]
    class DBufferRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_DrawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawDBufferSystem>,
            pub m_Settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>,
            pub m_DBufferClear: __il::Gc<crate::UnityEngine::Material>,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_ShaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub m_DBufferClearSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_DecalLayers: bool,
            pub m_DBufferDepth: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData>,
            pub _dBufferColorHandles_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub _depthHandle_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub dbufferHandles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DBufferRenderPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData;
        }
        methods {
            static fn Clear(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData>);
            inst fn Dispose();
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList, renderGraph: bool);
            inst fn InitPassData(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData>>);
            inst fn InitRendererListParams(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>) -> crate::UnityEngine::Rendering::RendererListParams;
            ctor fn New(dBufferClear: __il::Gc<crate::UnityEngine::Material>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>, drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawDBufferSystem>, decalLayers: bool);
            virtual(8) fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            static fn SetGlobalTextures(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData>);
            static fn SetKeywords(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass_PassData>);
            inst fn Setup_ByRef0(cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>) = "Setup";
            inst fn Setup_RTHandle1(cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>, depthTextureHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "Setup";
            inst fn _ctor(dBufferClear: __il::Gc<crate::UnityEngine::Material>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>, drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawDBufferSystem>, decalLayers: bool) = ".ctor";
            inst fn get_dBufferColorHandles() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>;
            inst fn get_dBufferDepth() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_depthHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn set_dBufferColorHandles(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>);
            inst fn set_depthHandle(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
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
            pub dBufferClear: __il::Gc<crate::UnityEngine::Material>,
            pub dBufferClearSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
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
