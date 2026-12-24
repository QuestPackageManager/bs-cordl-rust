use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextField", feature = "UnityEngine+UIElements+TextField")]
    class TextField: crate::UnityEngine::UIElements::TextInputBaseField_1<__il::Gc<__il::Il2CppString>> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextField+TextInput")]
            pub TextInput = crate::UnityEngine::UIElements::TextField_TextInput;
            #[cfg(feature = "UnityEngine+UIElements+TextField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::TextField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+TextField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::TextField_UxmlTraits;
        }
        methods {
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_i32__cordl_bool__cordl_bool_Il2CppChar2(label: __il::Gc<__il::Il2CppString>, maxLength: i32, multiline: bool, isPasswordField: bool, maskChar: __il::Il2CppChar);
            virtual(135) fn OnViewDataReady();
            virtual(159) fn SetValueWithoutNotify(newValue: __il::Gc<__il::Il2CppString>);
            virtual(162) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(164) fn UpdateTextFromValue();
            virtual(161) fn ValueToString(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_i32__cordl_bool__cordl_bool_Il2CppChar2(label: __il::Gc<__il::Il2CppString>, maxLength: i32, multiline: bool, isPasswordField: bool, maskChar: __il::Il2CppChar) = ".ctor";
            inst fn get_multiline() -> bool;
            inst fn get_textInput() -> __il::Gc<crate::UnityEngine::UIElements::TextField_TextInput>;
            virtual(148) fn get_value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_multiline(value: bool);
            virtual(149) fn set_value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextField+TextInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextField/TextInput", feature = "UnityEngine+UIElements+TextField+TextInput")]
    class TextField_TextInput: crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            virtual(141) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_multiline() -> bool;
            inst fn get_parentTextField() -> __il::Gc<crate::UnityEngine::UIElements::TextField>;
            inst fn set_multiline(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextField/UxmlFactory", feature = "UnityEngine+UIElements+TextField+UxmlFactory")]
    class TextField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::TextField>, __il::Gc<crate::UnityEngine::UIElements::TextField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextField/UxmlTraits", feature = "UnityEngine+UIElements+TextField+UxmlTraits")]
    class TextField_UxmlTraits: crate::UnityEngine::UIElements::TextInputBaseField_1_UxmlTraits<__il::Gc<__il::Il2CppString>> {
        fields {
            pub m_Multiline: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
