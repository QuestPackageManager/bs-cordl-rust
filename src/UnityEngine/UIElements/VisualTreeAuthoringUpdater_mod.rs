use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeAuthoringUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeAuthoringUpdater", feature = "UnityEngine+UIElements+VisualTreeAuthoringUpdater")]
    class VisualTreeAuthoringUpdater: crate::UnityEngine::UIElements::BaseVisualTreeUpdater {
        fields {
            pub m_RegisteredProcessors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::IVisualElementChangeProcessor>>>,
            pub m_ProcessorRegistrationList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::IVisualElementChangeProcessor>>>,
            pub m_ProcessorUnregistrationList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::IVisualElementChangeProcessor>>>,
            pub m_AttachedPanel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
            pub m_Changes1: __il::Gc<crate::UnityEngine::UIElements::AuthoringChanges>,
            pub m_Changes2: __il::Gc<crate::UnityEngine::UIElements::AuthoringChanges>,
            pub m_Accumulator: __il::Gc<crate::UnityEngine::UIElements::AuthoringChanges>,
            pub m_Notifier: __il::Gc<crate::UnityEngine::UIElements::AuthoringChanges>,
            pub m_AccumulatingChanges: bool,
        }
        methods {
            virtual(13) fn Dispose(disposing: bool);
            ctor fn New();
            inst fn OnHierarchyChange(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, _cordl_type: crate::UnityEngine::UIElements::HierarchyChangeType, additionalContext: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn OnPanelChanged(p: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn SwapBuffers();
            virtual(14) fn Update();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
            inst fn get_shouldUpdate() -> bool;
        }
    }
}
