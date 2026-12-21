use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RuntimeUIElementsBridge")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RuntimeUIElementsBridge", feature = "UnityEngine+UIElements+RuntimeUIElementsBridge")]
    class RuntimeUIElementsBridge: crate::UnityEngine::UIElements::UIElementsBridge {
        methods {
            ctor fn New();
            virtual(4) fn SetWantsMouseJumping(value: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
