use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CustomStyleResolvedEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CustomStyleResolvedEvent", feature = "UnityEngine+UIElements+CustomStyleResolvedEvent")]
    class CustomStyleResolvedEvent: crate::UnityEngine::UIElements::EventBase_1<__il::Gc<crate::UnityEngine::UIElements::CustomStyleResolvedEvent>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_customStyle() -> __il::Gc<crate::UnityEngine::UIElements::ICustomStyle>;
        }
    }
}
