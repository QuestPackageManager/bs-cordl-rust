use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalPreviewPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalPreviewPass", feature = "UnityEngine+Rendering+Universal+DecalPreviewPass")]
    class DecalPreviewPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass, fields_at = 0x5c {
        fields {
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_ShaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub m_ProfilingSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalPreviewPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::DecalPreviewPass_PassData;
        }
        methods {
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalPreviewPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList);
            ctor fn New();
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalPreviewPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalPreviewPass/PassData", feature = "UnityEngine+Rendering+Universal+DecalPreviewPass+PassData")]
    class DecalPreviewPass_PassData: __il::Il2CppObject {
        fields {
            pub rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
