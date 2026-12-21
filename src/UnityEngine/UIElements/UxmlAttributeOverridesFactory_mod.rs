use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlAttributeOverridesFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlAttributeOverridesFactory", feature = "UnityEngine+UIElements+UxmlAttributeOverridesFactory")]
    class UxmlAttributeOverridesFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, __il::Gc<crate::UnityEngine::UIElements::UxmlAttributeOverridesTraits>> {
        methods {
            virtual(13) fn Create(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_uxmlName() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_uxmlQualifiedName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
