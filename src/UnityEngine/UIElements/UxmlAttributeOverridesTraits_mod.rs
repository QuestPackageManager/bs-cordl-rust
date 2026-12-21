use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlAttributeOverridesTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlAttributeOverridesTraits", feature = "UnityEngine+UIElements+UxmlAttributeOverridesTraits")]
    class UxmlAttributeOverridesTraits: crate::UnityEngine::UIElements::UxmlTraits {
        fields {
            pub m_ElementName: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
