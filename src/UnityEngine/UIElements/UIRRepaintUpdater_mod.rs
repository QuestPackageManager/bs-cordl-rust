use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIRRepaintUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIRRepaintUpdater", feature = "UnityEngine+UIElements+UIRRepaintUpdater")]
    class UIRRepaintUpdater: crate::UnityEngine::UIElements::BaseVisualTreeUpdater {
        implements {
            crate::UnityEngine::UIElements::IPanelRenderer,
        }
        fields {
            pub attachedPanel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
            pub renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>,
            pub m_ForceGammaRendering: bool,
            pub m_VertexBudget: u32,
            pub m_TextureSlotCount: crate::UnityEngine::UIElements::TextureSlotCount,
            pub _drawStats_k__BackingField: bool,
            pub _breakBatches_k__BackingField: bool,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn AttachToPanel();
            virtual(24) fn CreateRenderChain() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>;
            inst fn DestroyRenderChain();
            inst fn DetachFromPanel();
            virtual(13) fn Dispose(disposing: bool);
            inst fn InitRenderChain();
            ctor fn New();
            static fn OnGraphicsResourcesRecreate(recreate: bool);
            inst fn OnPanelAtlasChanged();
            inst fn OnPanelChanged(obj: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn OnPanelDrawsInCamerasChanged();
            inst fn OnPanelHierarchyChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, changeType: crate::UnityEngine::UIElements::HierarchyChangeType, additionalContext: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn OnPanelIsFlatChanged();
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn Render();
            inst fn Reset();
            inst fn ResetAllElementsDataRecursive(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(14) fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_breakBatches() -> bool;
            inst fn get_disposed() -> bool;
            inst fn get_drawStats() -> bool;
            inst fn get_forceGammaRendering() -> bool;
            virtual(12) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
            inst fn get_textureSlotCount() -> crate::UnityEngine::UIElements::TextureSlotCount;
            inst fn get_vertexBudget() -> u32;
            inst fn set_disposed(value: bool);
            inst fn set_forceGammaRendering(value: bool);
            inst fn set_textureSlotCount(value: crate::UnityEngine::UIElements::TextureSlotCount);
            inst fn set_vertexBudget(value: u32);
        }
    }
}
