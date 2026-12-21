use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseUpEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseUpEvent", feature = "UnityEngine+UIElements+MouseUpEvent")]
    class MouseUpEvent: crate::UnityEngine::UIElements::MouseEventBase_1<__il::Gc<crate::UnityEngine::UIElements::MouseUpEvent>> {
        methods {
            static fn GetPooled_PointerCancelEvent2(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::PointerCancelEvent>) -> __il::Gc<crate::UnityEngine::UIElements::MouseUpEvent> = "GetPooled";
            static fn GetPooled_PointerMoveEvent1(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>) -> __il::Gc<crate::UnityEngine::UIElements::MouseUpEvent> = "GetPooled";
            static fn GetPooled_PointerUpEvent0(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>) -> __il::Gc<crate::UnityEngine::UIElements::MouseUpEvent> = "GetPooled";
            virtual(13) fn Init();
            inst fn LocalInit();
            static fn MakeFromPointerEvent(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> __il::Gc<crate::UnityEngine::UIElements::MouseUpEvent>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
