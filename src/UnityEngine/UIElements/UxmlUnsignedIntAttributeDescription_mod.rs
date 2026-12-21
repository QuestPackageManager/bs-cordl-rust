use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlUnsignedIntAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlUnsignedIntAttributeDescription", feature = "UnityEngine+UIElements+UxmlUnsignedIntAttributeDescription")]
    class UxmlUnsignedIntAttributeDescription: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<u32> {
        methods {
            static fn ConvertValueToUInt(v: __il::Gc<__il::Il2CppString>, defaultValue: u32) -> u32;
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> u32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
