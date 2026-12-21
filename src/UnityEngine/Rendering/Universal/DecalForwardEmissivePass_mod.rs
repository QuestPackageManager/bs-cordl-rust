use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalForwardEmissivePass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalForwardEmissivePass", feature = "UnityEngine+Rendering+Universal+DecalForwardEmissivePass")]
    class DecalForwardEmissivePass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_ShaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub m_DrawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawFowardEmissiveSystem>,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalForwardEmissivePass_PassData>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalForwardEmissivePass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::DecalForwardEmissivePass_PassData;
        }
        methods {
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalForwardEmissivePass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList);
            inst fn InitPassData(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalForwardEmissivePass_PassData>>);
            inst fn InitRendererListParams(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>) -> crate::UnityEngine::Rendering::RendererListParams;
            ctor fn New(drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawFowardEmissiveSystem>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawFowardEmissiveSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalForwardEmissivePass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalForwardEmissivePass/PassData", feature = "UnityEngine+Rendering+Universal+DecalForwardEmissivePass+PassData")]
    class DecalForwardEmissivePass_PassData: __il::Il2CppObject {
        fields {
            pub drawSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawFowardEmissiveSystem>,
            pub rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
