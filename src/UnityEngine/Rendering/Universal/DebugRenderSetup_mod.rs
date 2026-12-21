use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugRenderSetup")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugRenderSetup", feature = "UnityEngine+Rendering+Universal+DebugRenderSetup")]
    class DebugRenderSetup: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_DebugHandler: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler>,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_Index: i32,
        }
        methods {
            inst fn Begin(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>);
            inst fn CreateDrawingSettings(drawingSettings: crate::UnityEngine::Rendering::DrawingSettings) -> crate::UnityEngine::Rendering::DrawingSettings;
            inst fn CreateRendererList_RenderGraph1(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, drawingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::DrawingSettings>, filteringSettings: __il::ByRefMut<crate::UnityEngine::Rendering::FilteringSettings>, renderStateBlock: __il::ByRefMut<crate::UnityEngine::Rendering::RenderStateBlock>, rendererListHdl: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>) = "CreateRendererList";
            inst fn CreateRendererList_ScriptableRenderContext0(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, drawingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::DrawingSettings>, filteringSettings: __il::ByRefMut<crate::UnityEngine::Rendering::FilteringSettings>, renderStateBlock: __il::ByRefMut<crate::UnityEngine::Rendering::RenderStateBlock>, rendererList: __il::ByRefMut<crate::UnityEngine::Rendering::RendererList>) = "CreateRendererList";
            inst fn Dispose();
            inst fn DrawWithRendererList(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, rendererList: __il::ByRefMut<crate::UnityEngine::Rendering::RendererList>);
            inst fn End(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>);
            inst fn GetIndex() -> i32;
            inst fn GetRenderStateBlock(renderStateBlock: crate::UnityEngine::Rendering::RenderStateBlock) -> crate::UnityEngine::Rendering::RenderStateBlock;
            ctor fn New(debugHandler: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler>, index: i32, filteringSettings: crate::UnityEngine::Rendering::FilteringSettings);
            inst fn _ctor(debugHandler: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler>, index: i32, filteringSettings: crate::UnityEngine::Rendering::FilteringSettings) = ".ctor";
            inst fn get_LightingSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting>;
            inst fn get_MaterialSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial>;
            inst fn get_RenderingSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>;
        }
    }
}
