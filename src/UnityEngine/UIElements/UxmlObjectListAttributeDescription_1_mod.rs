use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectListAttributeDescription_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlObjectListAttributeDescription`1", feature = "UnityEngine+UIElements+UxmlObjectListAttributeDescription_1")]
    class UxmlObjectListAttributeDescription_1<T>: crate::UnityEngine::UIElements::UxmlObjectAttributeDescription_1<__il::Gc<crate::System::Collections::Generic::List_1<T>>> {
        methods {
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
