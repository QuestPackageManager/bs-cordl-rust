use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSelectorPart")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleSelectorPart", feature = "UnityEngine+UIElements+StyleSelectorPart")]
    struct StyleSelectorPart {
        fields {
            pub m_Value: __il::Gc<__il::Il2CppString>,
            pub m_Type: crate::UnityEngine::UIElements::StyleSelectorType,
            pub tempData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn CreateClass(className: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::StyleSelectorPart;
            static fn CreateId(Id: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::StyleSelectorPart;
            static fn CreatePredicate(predicate: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::UIElements::StyleSelectorPart;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_type() -> crate::UnityEngine::UIElements::StyleSelectorType;
            inst fn get_value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_type(value: crate::UnityEngine::UIElements::StyleSelectorType);
            inst fn set_value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
