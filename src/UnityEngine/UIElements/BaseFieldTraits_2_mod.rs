use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseFieldTraits_2")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseFieldTraits`2", feature = "UnityEngine+UIElements+BaseFieldTraits_2")]
    class BaseFieldTraits_2<TValueType, TValueUxmlAttributeType>: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<TValueType> {
        fields {
            pub m_Value: TValueUxmlAttributeType,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
