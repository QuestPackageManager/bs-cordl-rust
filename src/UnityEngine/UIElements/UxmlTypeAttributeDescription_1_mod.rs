use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlTypeAttributeDescription_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlTypeAttributeDescription`1", feature = "UnityEngine+UIElements+UxmlTypeAttributeDescription_1")]
    class UxmlTypeAttributeDescription_1<TBase>: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<__il::Gc<crate::System::Type>> {
        methods {
            inst fn ConvertValueToType(v: __il::Gc<__il::Il2CppString>, defaultValue: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::System::Type>;
            ctor fn New();
            inst fn _GetValueFromBag_b__3_0(s: __il::Gc<__il::Il2CppString>, type1: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type> = "<GetValueFromBag>b__3_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
