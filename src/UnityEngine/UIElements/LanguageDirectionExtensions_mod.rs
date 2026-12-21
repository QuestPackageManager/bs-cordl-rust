use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+LanguageDirectionExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "LanguageDirectionExtensions", feature = "UnityEngine+UIElements+LanguageDirectionExtensions")]
    class LanguageDirectionExtensions: __il::Il2CppObject {
        methods {
            static fn toTextCore(dir: crate::UnityEngine::UIElements::LanguageDirection) -> crate::UnityEngine::TextCore::LanguageDirection;
        }
    }
}
