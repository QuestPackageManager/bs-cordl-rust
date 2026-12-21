use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseDownEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseDownEvent", feature = "UnityEngine+UIElements+MouseDownEvent")]
    class MouseDownEvent: crate::UnityEngine::UIElements::MouseEventBase_1<__il::Gc<crate::UnityEngine::UIElements::MouseDownEvent>> {
        methods {
            static fn GetPooled_PointerDownEvent0(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>) -> __il::Gc<crate::UnityEngine::UIElements::MouseDownEvent> = "GetPooled";
            static fn GetPooled_PointerMoveEvent1(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>) -> __il::Gc<crate::UnityEngine::UIElements::MouseDownEvent> = "GetPooled";
            virtual(13) fn Init();
            inst fn LocalInit();
            static fn MakeFromPointerEvent(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> __il::Gc<crate::UnityEngine::UIElements::MouseDownEvent>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
