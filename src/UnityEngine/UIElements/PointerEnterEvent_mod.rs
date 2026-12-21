use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerEnterEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerEnterEvent", feature = "UnityEngine+UIElements+PointerEnterEvent")]
    class PointerEnterEvent: crate::UnityEngine::UIElements::PointerEventBase_1<__il::Gc<crate::UnityEngine::UIElements::PointerEnterEvent>> {
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            virtual(7) fn PreDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
