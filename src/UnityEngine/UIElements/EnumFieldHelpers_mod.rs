use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EnumFieldHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EnumFieldHelpers", feature = "UnityEngine+UIElements+EnumFieldHelpers")]
    class EnumFieldHelpers: __il::Il2CppObject {
        methods {
            static fn ExtractValue(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, resEnumType: __il::ByRefMut<__il::Gc<crate::System::Type>>, resEnumValue: __il::ByRefMut<__il::Gc<crate::System::Enum>>, resIncludeObsoleteValues: __il::ByRefMut<bool>) -> bool;
        }
    }
}
