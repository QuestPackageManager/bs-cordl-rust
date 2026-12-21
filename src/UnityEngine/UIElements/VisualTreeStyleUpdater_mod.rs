use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeStyleUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeStyleUpdater", feature = "UnityEngine+UIElements+VisualTreeStyleUpdater")]
    class VisualTreeStyleUpdater: crate::UnityEngine::UIElements::BaseVisualTreeUpdater {
        fields {
            pub m_ApplyStyleUpdateList: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_TransitionPropertyUpdateList: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_IsApplyingStyles: bool,
            pub m_Version: u32,
            pub m_LastVersion: u32,
            pub m_StyleContextHierarchyTraversal: __il::Gc<crate::UnityEngine::UIElements::VisualTreeStyleUpdaterTraversal>,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn ApplyStyles();
            virtual(13) fn Dispose(disposing: bool);
            ctor fn New();
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            virtual(14) fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_disposed() -> bool;
            virtual(12) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
            inst fn set_disposed(value: bool);
        }
    }
}
