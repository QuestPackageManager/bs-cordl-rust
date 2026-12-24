use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseVisualTreeHierarchyTrackerUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVisualTreeHierarchyTrackerUpdater", feature = "UnityEngine+UIElements+BaseVisualTreeHierarchyTrackerUpdater")]
    class BaseVisualTreeHierarchyTrackerUpdater: crate::UnityEngine::UIElements::BaseVisualTreeUpdater, contract = BaseVisualTreeHierarchyTrackerUpdater_Methods {
        fields {
            pub m_State: crate::UnityEngine::UIElements::BaseVisualTreeHierarchyTrackerUpdater_State,
            pub m_CurrentChangeElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_CurrentChangeParent: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BaseVisualTreeHierarchyTrackerUpdater+State")]
            pub State = crate::UnityEngine::UIElements::BaseVisualTreeHierarchyTrackerUpdater_State;
        }
        methods {
            ctor fn New();
            abstract(16) fn OnHierarchyChange(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, _cordl_type: crate::UnityEngine::UIElements::HierarchyChangeType);
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn ProcessAddOrMove(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn ProcessNewChange(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn ProcessRemove(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(14) fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseVisualTreeHierarchyTrackerUpdater+State")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVisualTreeHierarchyTrackerUpdater/State")]
    enum BaseVisualTreeHierarchyTrackerUpdater_State: i32 {
        TrackingAddOrMove = 1i32,
        TrackingRemove = 2i32,
        Waiting = 0i32,
    }
}
