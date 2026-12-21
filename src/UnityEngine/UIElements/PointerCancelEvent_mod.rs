use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerCancelEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerCancelEvent", feature = "UnityEngine+UIElements+PointerCancelEvent")]
    class PointerCancelEvent: crate::UnityEngine::UIElements::PointerEventBase_1<__il::Gc<crate::UnityEngine::UIElements::PointerCancelEvent>> {
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            virtual(45) fn GetPooledCompatibilityMouseEvent() -> __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            virtual(9) fn PostDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(7) fn PreDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
