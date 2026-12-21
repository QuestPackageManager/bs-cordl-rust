use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseOutEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseOutEvent", feature = "UnityEngine+UIElements+MouseOutEvent")]
    class MouseOutEvent: crate::UnityEngine::UIElements::MouseEventBase_1<__il::Gc<crate::UnityEngine::UIElements::MouseOutEvent>> {
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            ctor fn New();
            virtual(7) fn PreDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
