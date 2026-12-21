use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlAssetAttributeDescription_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlAssetAttributeDescription`1", feature = "UnityEngine+UIElements+UxmlAssetAttributeDescription_1")]
    class UxmlAssetAttributeDescription_1<T>: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<T> {
        methods {
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> T;
            ctor fn New();
            inst fn TryGetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, value: __il::ByRefMut<T>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
