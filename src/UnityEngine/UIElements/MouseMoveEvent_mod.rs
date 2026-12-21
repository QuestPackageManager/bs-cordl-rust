use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseMoveEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseMoveEvent", feature = "UnityEngine+UIElements+MouseMoveEvent")]
    class MouseMoveEvent: crate::UnityEngine::UIElements::MouseEventBase_1<__il::Gc<crate::UnityEngine::UIElements::MouseMoveEvent>> {
        methods {
            static fn GetPooled(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>) -> __il::Gc<crate::UnityEngine::UIElements::MouseMoveEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
