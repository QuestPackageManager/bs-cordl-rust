use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlTemplateTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlTemplateTraits", feature = "UnityEngine+UIElements+UxmlTemplateTraits")]
    class UxmlTemplateTraits: crate::UnityEngine::UIElements::UxmlTraits {
        fields {
            pub m_Name: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_Path: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_Src: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
