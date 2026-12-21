use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ClickEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ClickEvent", feature = "UnityEngine+UIElements+ClickEvent")]
    class ClickEvent: crate::UnityEngine::UIElements::PointerEventBase_1<__il::Gc<crate::UnityEngine::UIElements::ClickEvent>> {
        methods {
            static fn GetPooled(pointerEvent: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>, clickCount: i32) -> __il::Gc<crate::UnityEngine::UIElements::ClickEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
