use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Focusable")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Focusable", feature = "UnityEngine+UIElements+Focusable")]
    class Focusable: crate::UnityEngine::UIElements::CallbackEventHandler, contract = Focusable_Methods {
        fields {
            pub m_Focusable: bool,
            pub m_TabIndex: i32,
            pub m_DelegatesFocus: bool,
            pub m_ExcludeFromFocusRing: bool,
            pub _isEligibleToReceiveFocusFromDisabledChild_k__BackingField: bool,
        }
        methods {
            virtual(20) fn Blur();
            inst fn BlurImmediately();
            virtual(19) fn Focus();
            static fn GetFirstFocusableChild(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn GetFocusDelegate() -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(18) fn get_canGrabFocus() -> bool;
            inst fn get_delegatesFocus() -> bool;
            inst fn get_excludeFromFocusRing() -> bool;
            abstract(15) fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
            virtual(16) fn get_focusable() -> bool;
            inst fn get_isEligibleToReceiveFocusFromDisabledChild() -> bool;
            inst fn get_tabIndex() -> i32;
            inst fn set_delegatesFocus(value: bool);
            inst fn set_excludeFromFocusRing(value: bool);
            virtual(17) fn set_focusable(value: bool);
            inst fn set_isEligibleToReceiveFocusFromDisabledChild(value: bool);
            inst fn set_tabIndex(value: i32);
        }
    }
}
