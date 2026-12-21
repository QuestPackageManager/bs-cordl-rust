use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlLongAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlLongAttributeDescription", feature = "UnityEngine+UIElements+UxmlLongAttributeDescription")]
    class UxmlLongAttributeDescription: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<i64> {
        methods {
            static fn ConvertValueToLong(v: __il::Gc<__il::Il2CppString>, defaultValue: i64) -> i64;
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> i64;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
