use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IFocusRing")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IFocusRing", feature = "UnityEngine+UIElements+IFocusRing")]
    interface IFocusRing, contract = IFocusRing_Methods {
        methods {
            virtual(0) fn GetFocusChangeDirection(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, e: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>;
            virtual(1) fn GetNextFocusable(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>) -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
        }
    }
}
