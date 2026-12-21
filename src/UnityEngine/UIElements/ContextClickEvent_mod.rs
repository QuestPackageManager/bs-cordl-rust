use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ContextClickEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ContextClickEvent", feature = "UnityEngine+UIElements+ContextClickEvent")]
    class ContextClickEvent: crate::UnityEngine::UIElements::MouseEventBase_1<__il::Gc<crate::UnityEngine::UIElements::ContextClickEvent>> {
        methods {
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
