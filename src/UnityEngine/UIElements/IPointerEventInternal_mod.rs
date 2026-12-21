use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPointerEventInternal")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IPointerEventInternal", feature = "UnityEngine+UIElements+IPointerEventInternal")]
    interface IPointerEventInternal {
        methods {
            virtual(2) fn get_compatibilityMouseEvent() -> __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>;
            virtual(0) fn get_triggeredByOS() -> bool;
            virtual(3) fn set_compatibilityMouseEvent(value: __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>);
            virtual(4) fn set_displayIndex(value: i32);
            virtual(1) fn set_triggeredByOS(value: bool);
        }
    }
}
