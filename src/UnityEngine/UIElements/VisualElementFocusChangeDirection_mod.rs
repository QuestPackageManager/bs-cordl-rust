use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementFocusChangeDirection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementFocusChangeDirection", feature = "UnityEngine+UIElements+VisualElementFocusChangeDirection")]
    class VisualElementFocusChangeDirection: crate::UnityEngine::UIElements::FocusChangeDirection {
        methods {
            ctor fn New(value: i32);
            inst fn _ctor(value: i32) = ".ctor";
            static fn get_left() -> __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>;
            static fn get_right() -> __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>;
        }
    }
}
