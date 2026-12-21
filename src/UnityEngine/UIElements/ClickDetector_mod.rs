use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ClickDetector")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ClickDetector", feature = "UnityEngine+UIElements+ClickDetector")]
    class ClickDetector: __il::Il2CppObject {
        fields {
            pub m_ClickStatus: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::ClickDetector_ButtonClickStatus>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+ClickDetector+ButtonClickStatus")]
            pub ButtonClickStatus = crate::UnityEngine::UIElements::ClickDetector_ButtonClickStatus;
        }
        methods {
            inst fn CancelClickTracking(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn Cleanup(elements: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            static fn ContainsPointer(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, pe: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> bool;
            ctor fn New();
            inst fn ProcessEvent<TEvent>(evt: __il::Gc<crate::UnityEngine::UIElements::PointerEventBase_1<TEvent>>);
            inst fn SendClickEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn StartClickTracking(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn _ctor() = ".ctor";
            static fn get_s_DoubleClickTime() -> i32;
            static fn set_s_DoubleClickTime(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ClickDetector+ButtonClickStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ClickDetector/ButtonClickStatus", feature = "UnityEngine+UIElements+ClickDetector+ButtonClickStatus")]
    class ClickDetector_ButtonClickStatus: __il::Il2CppObject {
        fields {
            pub m_Target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_PointerDownPosition: crate::UnityEngine::Vector3,
            pub m_LastPointerDownTime: i64,
            pub m_ClickCount: i32,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
