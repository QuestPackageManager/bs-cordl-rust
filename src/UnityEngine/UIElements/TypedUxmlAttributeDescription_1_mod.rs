use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TypedUxmlAttributeDescription_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TypedUxmlAttributeDescription`1", feature = "UnityEngine+UIElements+TypedUxmlAttributeDescription_1")]
    class TypedUxmlAttributeDescription_1<T>: crate::UnityEngine::UIElements::UxmlAttributeDescription {
        fields {
            pub _defaultValue_k__BackingField: T,
        }
        methods {
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> T;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_defaultValue() -> T;
            inst fn set_defaultValue(value: T);
        }
    }
}
