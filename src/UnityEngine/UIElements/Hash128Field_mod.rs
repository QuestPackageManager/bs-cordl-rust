use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Hash128Field")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Hash128Field", feature = "UnityEngine+UIElements+Hash128Field")]
    class Hash128Field: crate::UnityEngine::UIElements::TextInputBaseField_1<crate::UnityEngine::Hash128> {
        fields {
            pub m_UpdateTextFromValue: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Hash128Field+Hash128Input")]
            pub Hash128Input = crate::UnityEngine::UIElements::Hash128Field_Hash128Input;
            #[cfg(feature = "UnityEngine+UIElements+Hash128Field+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Hash128Field_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Hash128Field+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Hash128Field_UxmlTraits;
        }
        methods {
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New_0();
            ctor fn New_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32);
            virtual(153) fn SetValueWithoutNotify(newValue: crate::UnityEngine::Hash128);
            virtual(156) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Hash128;
            virtual(158) fn UpdateTextFromValue();
            virtual(157) fn UpdateValueFromText();
            virtual(155) fn ValueToString(value: crate::UnityEngine::Hash128) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32_1(label: __il::Gc<__il::Il2CppString>, maxLength: i32) = ".ctor";
            virtual(143) fn get_value() -> crate::UnityEngine::Hash128;
            virtual(144) fn set_value(value: crate::UnityEngine::Hash128);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Hash128Field+Hash128Input")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Hash128Field/Hash128Input", feature = "UnityEngine+UIElements+Hash128Field+Hash128Input")]
    class Hash128Field_Hash128Input: crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<crate::UnityEngine::Hash128> {
        methods {
            virtual(137) fn AcceptCharacter(c: char) -> bool;
            ctor fn New();
            static fn Parse(str: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Hash128;
            virtual(136) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Hash128;
            inst fn _ctor() = ".ctor";
            inst fn get_allowedCharacters() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Hash128Field+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Hash128Field/UxmlFactory", feature = "UnityEngine+UIElements+Hash128Field+UxmlFactory")]
    class Hash128Field_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Hash128Field>, __il::Gc<crate::UnityEngine::UIElements::Hash128Field_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Hash128Field+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Hash128Field/UxmlTraits", feature = "UnityEngine+UIElements+Hash128Field+UxmlTraits")]
    class Hash128Field_UxmlTraits: crate::UnityEngine::UIElements::TextValueFieldTraits_2<crate::UnityEngine::Hash128, __il::Gc<crate::UnityEngine::UIElements::UxmlHash128AttributeDescription>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
