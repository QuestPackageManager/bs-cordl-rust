use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectAttributeDescription_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlObjectAttributeDescription`1", feature = "UnityEngine+UIElements+UxmlObjectAttributeDescription_1")]
    class UxmlObjectAttributeDescription_1<T>: __il::Il2CppObject {
        fields {
            pub _defaultValue_k__BackingField: T,
        }
        methods {
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> T;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_defaultValue() -> T;
        }
    }
}
