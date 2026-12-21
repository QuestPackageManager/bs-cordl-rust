use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugRendererLists")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugRendererLists", feature = "UnityEngine+Rendering+Universal+DebugRendererLists")]
    class DebugRendererLists: __il::Il2CppObject {
        fields {
            pub m_DebugHandler: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler>,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_DebugRenderSetups: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::DebugRenderSetup>>>,
            pub m_ActiveDebugRendererList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RendererList>>,
            pub m_ActiveDebugRendererListHdl: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>>,
        }
        methods {
            inst fn CreateDebugRenderSetups(filteringSettings: crate::UnityEngine::Rendering::FilteringSettings);
            inst fn CreateRendererListsWithDebugRenderState_RenderGraph1(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, drawingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::DrawingSettings>, filteringSettings: __il::ByRefMut<crate::UnityEngine::Rendering::FilteringSettings>, renderStateBlock: __il::ByRefMut<crate::UnityEngine::Rendering::RenderStateBlock>) = "CreateRendererListsWithDebugRenderState";
            inst fn CreateRendererListsWithDebugRenderState_ScriptableRenderContext0(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, drawingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::DrawingSettings>, filteringSettings: __il::ByRefMut<crate::UnityEngine::Rendering::FilteringSettings>, renderStateBlock: __il::ByRefMut<crate::UnityEngine::Rendering::RenderStateBlock>) = "CreateRendererListsWithDebugRenderState";
            inst fn DisposeDebugRenderLists();
            inst fn DrawWithRendererList(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>);
            ctor fn New(debugHandler: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler>, filteringSettings: crate::UnityEngine::Rendering::FilteringSettings);
            inst fn PrepareRendererListForRasterPass(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRasterRenderGraphBuilder>);
            inst fn _ctor(debugHandler: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler>, filteringSettings: crate::UnityEngine::Rendering::FilteringSettings) = ".ctor";
        }
    }
}
