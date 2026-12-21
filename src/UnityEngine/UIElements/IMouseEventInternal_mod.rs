use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMouseEventInternal")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMouseEventInternal", feature = "UnityEngine+UIElements+IMouseEventInternal")]
    interface IMouseEventInternal {
        methods {
            virtual(2) fn get_sourcePointerEvent() -> __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>;
            virtual(0) fn get_triggeredByOS() -> bool;
            virtual(3) fn set_sourcePointerEvent(value: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>);
            virtual(1) fn set_triggeredByOS(value: bool);
        }
    }
}
