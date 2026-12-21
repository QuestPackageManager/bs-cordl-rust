use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementFocusRing")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementFocusRing", feature = "UnityEngine+UIElements+VisualElementFocusRing")]
    class VisualElementFocusRing: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IFocusRing,
        }
        fields {
            pub root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _defaultFocusOrder_k__BackingField: crate::UnityEngine::UIElements::VisualElementFocusRing_DefaultFocusOrder,
            pub m_FocusRing: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing_FocusRingRecord>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+VisualElementFocusRing+DefaultFocusOrder")]
            pub DefaultFocusOrder = crate::UnityEngine::UIElements::VisualElementFocusRing_DefaultFocusOrder;
            #[cfg(feature = "UnityEngine+UIElements+VisualElementFocusRing+FocusRingRecord")]
            pub FocusRingRecord = crate::UnityEngine::UIElements::VisualElementFocusRing_FocusRingRecord;
        }
        methods {
            inst fn BuildRingForScopeRecursive(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, scopeIndex: __il::ByRefMut<i32>, scopeList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing_FocusRingRecord>>>);
            inst fn DoUpdate();
            inst fn FocusRingAutoIndexSort(a: __il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing_FocusRingRecord>, b: __il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing_FocusRingRecord>) -> i32;
            inst fn FocusRingSort(a: __il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing_FocusRingRecord>, b: __il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing_FocusRingRecord>) -> i32;
            inst fn GetFocusChangeDirection(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, e: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>;
            inst fn GetFocusableInternalIndex(f: __il::Gc<crate::UnityEngine::UIElements::Focusable>) -> i32;
            inst fn GetNextElementDepthFirst(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn GetNextFocusable(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>) -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn GetNextFocusableInSequence(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>) -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn GetNextFocusableInTree(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn GetPreviousElementDepthFirst(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn GetPreviousFocusableInTree(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dfo: crate::UnityEngine::UIElements::VisualElementFocusRing_DefaultFocusOrder);
            inst fn SortAndFlattenScopeLists(rootScopeList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing_FocusRingRecord>>>);
            inst fn _ctor(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dfo: crate::UnityEngine::UIElements::VisualElementFocusRing_DefaultFocusOrder) = ".ctor";
            inst fn get_defaultFocusOrder() -> crate::UnityEngine::UIElements::VisualElementFocusRing_DefaultFocusOrder;
            inst fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
            inst fn set_defaultFocusOrder(value: crate::UnityEngine::UIElements::VisualElementFocusRing_DefaultFocusOrder);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementFocusRing+DefaultFocusOrder")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementFocusRing/DefaultFocusOrder")]
    enum VisualElementFocusRing_DefaultFocusOrder: i32 {
        ChildOrder = 0i32,
        PositionXY = 1i32,
        PositionYX = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementFocusRing+FocusRingRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementFocusRing/FocusRingRecord", feature = "UnityEngine+UIElements+VisualElementFocusRing+FocusRingRecord")]
    class VisualElementFocusRing_FocusRingRecord: __il::Il2CppObject {
        fields {
            pub m_AutoIndex: i32,
            pub m_Focusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>,
            pub m_IsSlot: bool,
            pub m_ScopeNavigationOrder: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing_FocusRingRecord>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
