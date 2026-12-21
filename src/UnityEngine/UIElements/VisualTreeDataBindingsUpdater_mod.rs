use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeDataBindingsUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeDataBindingsUpdater", feature = "UnityEngine+UIElements+VisualTreeDataBindingsUpdater")]
    class VisualTreeDataBindingsUpdater: crate::UnityEngine::UIElements::BaseVisualTreeUpdater {
        fields {
            pub m_Updater: __il::Gc<crate::UnityEngine::UIElements::BindingUpdater>,
            pub m_BindingRegistrationRequests: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_DataSourceChangedRequests: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_RemovedElements: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_BoundsElement: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_VersionChanges: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::VisualTreeDataBindingsUpdater_VersionInfo>>,
            pub m_TrackedObjects: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>,
            pub m_RanUpdate: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::Binding>>>,
            pub m_KnownSources: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>,
            pub m_DirtyBindings: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::Binding>>>,
            pub m_AttachedPanel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+VisualTreeDataBindingsUpdater+VersionInfo")]
            pub VersionInfo = crate::UnityEngine::UIElements::VisualTreeDataBindingsUpdater_VersionInfo;
        }
        methods {
            inst fn CacheAndLogBindingResult(appliedOnUiCache: bool, bindingData: __il::ByRef<__il::Gc<crate::UnityEngine::UIElements::DataBindingManager_BindingData>>, result: __il::ByRef<crate::UnityEngine::UIElements::BindingResult>);
            virtual(13) fn Dispose(disposing: bool);
            inst fn GetDataSourceVersion(source: __il::Gc<__il::Il2CppObject>) -> crate::System::ValueTuple_2<bool, i64>;
            inst fn IsPrefix(prefix: __il::ByRef<crate::Unity::Properties::PropertyPath>, path: __il::ByRef<crate::Unity::Properties::PropertyPath>) -> bool;
            inst fn LogResult(result: __il::ByRef<crate::UnityEngine::UIElements::BindingResult>);
            ctor fn New();
            inst fn OnHierarchyChange(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, _cordl_type: crate::UnityEngine::UIElements::HierarchyChangeType, additionalContext: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn OnPanelChanged(p: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn ProcessAllBindingRequests();
            inst fn ProcessBindingRequests(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn ProcessDataSourceChangedRequests();
            inst fn ProcessPropertyChangedEvents(ranUpdate: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::Binding>>>);
            virtual(14) fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_bindingManager() -> __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>;
            virtual(12) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeDataBindingsUpdater+VersionInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeDataBindingsUpdater/VersionInfo", feature = "UnityEngine+UIElements+VisualTreeDataBindingsUpdater+VersionInfo")]
    struct VisualTreeDataBindingsUpdater_VersionInfo {
        fields {
            pub source: __il::Gc<__il::Il2CppObject>,
            pub version: i64,
        }
        methods {
            inst fn _ctor(source: __il::Gc<__il::Il2CppObject>, version: i64) = ".ctor";
        }
    }
}
