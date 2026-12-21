use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+NavigateFocusRing")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "NavigateFocusRing", feature = "UnityEngine+UIElements+NavigateFocusRing")]
    class NavigateFocusRing: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IFocusRing,
        }
        fields {
            pub m_Root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Ring: __il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+NavigateFocusRing+ChangeDirection")]
            pub ChangeDirection = crate::UnityEngine::UIElements::NavigateFocusRing_ChangeDirection;
            #[cfg(feature = "UnityEngine+UIElements+NavigateFocusRing+FocusableHierarchyTraversal")]
            pub FocusableHierarchyTraversal = crate::UnityEngine::UIElements::NavigateFocusRing_FocusableHierarchyTraversal;
        }
        methods {
            inst fn GetFocusChangeDirection(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, e: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>;
            virtual(6) fn GetNextFocusable(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>) -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn GetNextFocusable2D(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::NavigateFocusRing_ChangeDirection>, root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            static fn IsActive(v: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn IsNavigable(focusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>) -> bool;
            inst fn IsWorldSpaceNavigationValid(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, document: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIDocument>>) -> bool;
            ctor fn New(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _ctor(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+NavigateFocusRing+ChangeDirection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "NavigateFocusRing/ChangeDirection", feature = "UnityEngine+UIElements+NavigateFocusRing+ChangeDirection")]
    class NavigateFocusRing_ChangeDirection: crate::UnityEngine::UIElements::FocusChangeDirection {
        methods {
            ctor fn New(i: i32);
            inst fn _ctor(i: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+NavigateFocusRing+FocusableHierarchyTraversal")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "NavigateFocusRing/FocusableHierarchyTraversal", feature = "UnityEngine+UIElements+NavigateFocusRing+FocusableHierarchyTraversal")]
    struct NavigateFocusRing_FocusableHierarchyTraversal {
        fields {
            pub root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub currentFocusable: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub validRect: crate::UnityEngine::Rect,
            pub firstPass: bool,
            pub direction: __il::Gc<crate::UnityEngine::UIElements::NavigateFocusRing_ChangeDirection>,
        }
        methods {
            inst fn GetBestOverall(candidate: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bestSoFar: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn Order(a: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, b: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> i32;
            inst fn StrictOrder_Rect_Rect1(ra: crate::UnityEngine::Rect, rb: crate::UnityEngine::Rect) -> i32 = "StrictOrder";
            inst fn StrictOrder_VisualElement_VisualElement0(a: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, b: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> i32 = "StrictOrder";
            inst fn TieBreaker(ra: crate::UnityEngine::Rect, rb: crate::UnityEngine::Rect) -> i32;
            inst fn ValidateElement(v: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            inst fn ValidateHierarchyTraversal(v: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
        }
    }
}
