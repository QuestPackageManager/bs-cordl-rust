use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+KeyboardNavigationManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "KeyboardNavigationManipulator", feature = "UnityEngine+UIElements+KeyboardNavigationManipulator")]
    class KeyboardNavigationManipulator: crate::UnityEngine::UIElements::Manipulator {
        fields {
            pub m_Action: __il::Gc<crate::System::Action_2<crate::UnityEngine::UIElements::KeyboardNavigationOperation, __il::Gc<crate::UnityEngine::UIElements::EventBase>>>,
        }
        methods {
            inst fn Invoke(operation: crate::UnityEngine::UIElements::KeyboardNavigationOperation, evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New(action: __il::Gc<crate::System::Action_2<crate::UnityEngine::UIElements::KeyboardNavigationOperation, __il::Gc<crate::UnityEngine::UIElements::EventBase>>>);
            inst fn OnKeyDown(evt: __il::Gc<crate::UnityEngine::UIElements::KeyDownEvent>);
            inst fn OnNavigationCancel(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationCancelEvent>);
            inst fn OnNavigationMove(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationMoveEvent>);
            inst fn OnNavigationSubmit(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationSubmitEvent>);
            virtual(5) fn RegisterCallbacksOnTarget();
            virtual(6) fn UnregisterCallbacksFromTarget();
            static fn _OnKeyDown_g__GetOperation_4_0(arg0: __il::ByRefMut<__il::ValueTypePadding<8>>) -> crate::UnityEngine::UIElements::KeyboardNavigationOperation = "<OnKeyDown>g__GetOperation|4_0";
            inst fn _ctor(action: __il::Gc<crate::System::Action_2<crate::UnityEngine::UIElements::KeyboardNavigationOperation, __il::Gc<crate::UnityEngine::UIElements::EventBase>>>) = ".ctor";
        }
    }
}
