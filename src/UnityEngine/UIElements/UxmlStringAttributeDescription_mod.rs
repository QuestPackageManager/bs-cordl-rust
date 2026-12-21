use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlStringAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlStringAttributeDescription", feature = "UnityEngine+UIElements+UxmlStringAttributeDescription")]
    class UxmlStringAttributeDescription: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<__il::Gc<__il::Il2CppString>> {
        methods {
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn TryGetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
