use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIElementsBridge")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIElementsBridge", feature = "UnityEngine+UIElements+UIElementsBridge")]
    class UIElementsBridge: __il::Il2CppObject, contract = UIElementsBridge_Methods {
        methods {
            ctor fn New();
            abstract(4) fn SetWantsMouseJumping(value: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
