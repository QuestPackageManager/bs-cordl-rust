use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::UIElements::BaseFieldTraits_2<TValueType, TValueUxmlAttributeType>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextValueFieldTraits_2")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextValueFieldTraits`2", feature = "UnityEngine+UIElements+TextValueFieldTraits_2")]
    class TextValueFieldTraits_2<TValueType, TValueUxmlAttributeType>: crate::UnityEngine::UIElements::BaseFieldTraits_2<TValueType, TValueUxmlAttributeType>, parent_fields = 0x90 {
        __cordl_parent_m_Label: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        __cordl_parent_m_Value: TValueUxmlAttributeType,
    } {
        fields {
            pub m_PlaceholderText: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_HidePlaceholderOnFocus: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_IsReadOnly: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_IsDelayed: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
