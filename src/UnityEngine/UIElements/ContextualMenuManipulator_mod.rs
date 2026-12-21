use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ContextualMenuManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ContextualMenuManipulator", feature = "UnityEngine+UIElements+ContextualMenuManipulator")]
    class ContextualMenuManipulator: crate::UnityEngine::UIElements::PointerManipulator {
        fields {
            pub m_MenuBuilder: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>>>,
        }
        methods {
            inst fn DoDisplayMenu(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn IsOSXContextualMenuPlatform() -> bool;
            ctor fn New(menuBuilder: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>>>);
            inst fn OnContextualMenuEvent(evt: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>);
            inst fn OnKeyUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::KeyUpEvent>);
            inst fn OnPointerDownEventOSX(evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>);
            inst fn OnPointerMoveEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerMoveEventOSX(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>);
            inst fn OnPointerUpEventOSX(evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>);
            inst fn ProcessPointerEvent(evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>);
            virtual(5) fn RegisterCallbacksOnTarget();
            virtual(6) fn UnregisterCallbacksFromTarget();
            inst fn _ctor(menuBuilder: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>>>) = ".ctor";
        }
    }
}
