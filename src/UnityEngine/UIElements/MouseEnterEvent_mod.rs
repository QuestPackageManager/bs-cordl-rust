use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseEnterEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseEnterEvent", feature = "UnityEngine+UIElements+MouseEnterEvent")]
    class MouseEnterEvent: crate::UnityEngine::UIElements::MouseEventBase_1<__il::Gc<crate::UnityEngine::UIElements::MouseEnterEvent>> {
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
