use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlBoolAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlBoolAttributeDescription", feature = "UnityEngine+UIElements+UxmlBoolAttributeDescription")]
    class UxmlBoolAttributeDescription: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<bool> {
        methods {
            static fn ConvertValueToBool(v: __il::Gc<__il::Il2CppString>, defaultValue: bool) -> bool;
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
