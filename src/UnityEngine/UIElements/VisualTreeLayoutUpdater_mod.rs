use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeLayoutUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeLayoutUpdater", feature = "UnityEngine+UIElements+VisualTreeLayoutUpdater")]
    class VisualTreeLayoutUpdater: crate::UnityEngine::UIElements::BaseVisualTreeUpdater {
        fields {
            pub changeEventsList: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<crate::UnityEngine::Rect, crate::UnityEngine::Rect, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>>,
            pub missedHierarchyChangeEventsList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_TextJobSystem: __il::Gc<crate::UnityEngine::UIElements::TextJobSystem>,
        }
        methods {
            inst fn DispatchChangeEvents(changeEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<crate::UnityEngine::Rect, crate::UnityEngine::Rect, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>>, currentLayoutPass: i32);
            inst fn DispatchMissedHierarchyChangeEvents(missedHierarchyChangeEvents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, currentLayoutPass: i32);
            ctor fn New();
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            virtual(14) fn Update();
            static fn UpdateHierarchyDisplayed(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, changeEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<crate::UnityEngine::Rect, crate::UnityEngine::Rect, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>>, inheritedDisplayed: bool) -> bool;
            inst fn UpdateSubTree(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, changeEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<crate::UnityEngine::Rect, crate::UnityEngine::Rect, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>>);
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
        }
    }
}
