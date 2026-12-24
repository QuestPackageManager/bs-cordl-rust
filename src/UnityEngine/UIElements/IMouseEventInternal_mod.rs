use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMouseEventInternal")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMouseEventInternal", feature = "UnityEngine+UIElements+IMouseEventInternal")]
    interface IMouseEventInternal, contract = IMouseEventInternal_Methods {
        methods {
            virtual(0) fn get_sourcePointerEvent() -> __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>;
        }
    }
}
