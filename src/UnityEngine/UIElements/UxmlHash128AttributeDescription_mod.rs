use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlHash128AttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlHash128AttributeDescription", feature = "UnityEngine+UIElements+UxmlHash128AttributeDescription")]
    class UxmlHash128AttributeDescription: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<crate::UnityEngine::Hash128> {
        methods {
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> crate::UnityEngine::Hash128;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
