use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlImageAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlImageAttributeDescription", feature = "UnityEngine+UIElements+UxmlImageAttributeDescription")]
    class UxmlImageAttributeDescription: crate::UnityEngine::UIElements::UxmlAttributeDescription {
        fields {
            pub m_AssetType: __il::Gc<crate::System::Type>,
            pub _defaultValue_k__BackingField: crate::UnityEngine::UIElements::Background,
        }
        methods {
            inst fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> crate::UnityEngine::UIElements::Background;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_defaultValue(value: crate::UnityEngine::UIElements::Background);
        }
    }
}
