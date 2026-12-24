use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPointerEventInternal")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IPointerEventInternal", feature = "UnityEngine+UIElements+IPointerEventInternal")]
    interface IPointerEventInternal, contract = IPointerEventInternal_Methods {
        methods {
            virtual(0) fn get_compatibilityMouseEvent() -> __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>;
        }
    }
}
