use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlTraits", feature = "UnityEngine+UIElements+UxmlTraits")]
    class UxmlTraits: crate::UnityEngine::UIElements::BaseUxmlTraits, contract = UxmlTraits_Methods {
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
