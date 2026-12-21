use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+KeyboardEventExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "KeyboardEventExtensions", feature = "UnityEngine+UIElements+KeyboardEventExtensions")]
    class KeyboardEventExtensions: __il::Il2CppObject {
        methods {
            static fn ShouldSendNavigationMoveEvent(e: __il::Gc<crate::UnityEngine::UIElements::KeyDownEvent>) -> bool;
            static fn ShouldSendNavigationMoveEventRuntime(e: __il::Gc<crate::UnityEngine::Event>) -> bool;
        }
    }
}
