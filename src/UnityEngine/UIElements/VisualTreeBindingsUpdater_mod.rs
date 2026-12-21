use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeBindingsUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeBindingsUpdater", feature = "UnityEngine+UIElements+VisualTreeBindingsUpdater")]
    class VisualTreeBindingsUpdater: crate::UnityEngine::UIElements::BaseVisualTreeHierarchyTrackerUpdater {
        fields {
            pub m_ElementsWithBindings: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_ElementsToAdd: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_ElementsToRemove: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_LastUpdateTime: i64,
            pub m_ElementsToBind: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub _temporaryObjectCache_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub updatedBindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::IBinding>>>,
        }
        methods {
            static fn CurrentTime() -> i64;
            virtual(13) fn Dispose(disposing: bool);
            static fn GetAdditionalBinding(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::IBinding>;
            inst fn GetBindingObjectFromElement(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::IBinding>;
            ctor fn New();
            virtual(16) fn OnHierarchyChange(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, _cordl_type: crate::UnityEngine::UIElements::HierarchyChangeType);
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn PerformTrackingOperations();
            static fn ShouldProcessBindings(startTime: i64) -> bool;
            inst fn StartTracking(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn StartTrackingRecursive(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn StopTracking(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn StopTrackingRecursive(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(14) fn Update();
            inst fn UpdateBindings();
            inst fn _ctor() = ".ctor";
            static fn get_disableBindingsThrottling() -> bool;
            virtual(12) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
            inst fn get_temporaryObjectCache() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
        }
    }
}
