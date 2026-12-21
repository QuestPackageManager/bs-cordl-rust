use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalScreenSpaceRenderPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalScreenSpaceRenderPass", feature = "UnityEngine+Rendering+Universal+DecalScreenSpaceRenderPass")]
    class DecalScreenSpaceRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_ShaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub m_DrawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawScreenSpaceSystem>,
            pub m_Settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>,
            pub m_DecalLayers: bool,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceRenderPass_PassData>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalScreenSpaceRenderPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::DecalScreenSpaceRenderPass_PassData;
        }
        methods {
            inst fn CreateRenderListParams(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>) -> crate::UnityEngine::Rendering::RendererListParams;
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceRenderPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList);
            inst fn InitPassData(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceRenderPass_PassData>>);
            ctor fn New(settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>, drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawScreenSpaceSystem>, decalLayers: bool);
            virtual(8) fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>, drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawScreenSpaceSystem>, decalLayers: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalScreenSpaceRenderPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalScreenSpaceRenderPass/PassData", feature = "UnityEngine+Rendering+Universal+DecalScreenSpaceRenderPass+PassData")]
    class DecalScreenSpaceRenderPass_PassData: __il::Il2CppObject {
        fields {
            pub drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawScreenSpaceSystem>,
            pub settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>,
            pub decalLayers: bool,
            pub isGLDevice: bool,
            pub colorTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
