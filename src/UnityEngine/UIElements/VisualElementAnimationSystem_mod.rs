use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementAnimationSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementAnimationSystem", feature = "UnityEngine+UIElements+VisualElementAnimationSystem")]
    class VisualElementAnimationSystem: crate::UnityEngine::UIElements::BaseVisualTreeUpdater {
        fields {
            pub m_Animations: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate>>>,
            pub m_IterationList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate>>>,
            pub m_HasNewAnimations: bool,
            pub m_IterationListDirty: bool,
            pub lastUpdate: f64,
        }
        methods {
            ctor fn New();
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn RegisterAnimation(anim: __il::Gc<crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate>);
            inst fn RegisterAnimations(anims: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate>>>);
            inst fn UnregisterAnimation(anim: __il::Gc<crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate>);
            inst fn UnregisterAnimations(anims: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Experimental::IValueAnimationUpdate>>>);
            virtual(14) fn Update();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
            static fn get_stylePropertyAnimationProfilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
        }
    }
}
