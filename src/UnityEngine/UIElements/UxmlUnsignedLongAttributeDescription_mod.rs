use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlUnsignedLongAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlUnsignedLongAttributeDescription", feature = "UnityEngine+UIElements+UxmlUnsignedLongAttributeDescription")]
    class UxmlUnsignedLongAttributeDescription: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<u64> {
        methods {
            static fn ConvertValueToUlong(v: __il::Gc<__il::Il2CppString>, defaultValue: u64) -> u64;
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> u64;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
