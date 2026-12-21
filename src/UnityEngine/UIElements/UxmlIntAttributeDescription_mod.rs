use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlIntAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlIntAttributeDescription", feature = "UnityEngine+UIElements+UxmlIntAttributeDescription")]
    class UxmlIntAttributeDescription: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<i32> {
        methods {
            static fn ConvertValueToInt(v: __il::Gc<__il::Il2CppString>, defaultValue: i32) -> i32;
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> i32;
            ctor fn New();
            inst fn TryGetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, value: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
