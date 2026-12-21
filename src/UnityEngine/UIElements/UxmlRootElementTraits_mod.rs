use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlRootElementTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlRootElementTraits", feature = "UnityEngine+UIElements+UxmlRootElementTraits")]
    class UxmlRootElementTraits: crate::UnityEngine::UIElements::UxmlTraits {
        fields {
            pub m_Name: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_Class: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
