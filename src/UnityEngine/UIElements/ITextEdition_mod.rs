use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ITextEdition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ITextEdition", feature = "UnityEngine+UIElements+ITextEdition")]
    interface ITextEdition, contract = ITextEdition_Methods {
        methods {
            virtual(25) fn CullString(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn RestoreValueAndText();
            virtual(10) fn SaveValueAndText();
            virtual(24) fn UpdateText(value: __il::Gc<__il::Il2CppString>);
            virtual(12) fn get_AcceptCharacter() -> __il::Gc<crate::System::Func_2<__il::Il2CppChar, bool>>;
            virtual(22) fn get_GetDefaultValueType() -> __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>>;
            virtual(20) fn get_MoveFocusToCompositeRoot() -> __il::Gc<crate::System::Action>;
            virtual(14) fn get_UpdateScrollOffset() -> __il::Gc<crate::System::Action_1<bool>>;
            virtual(18) fn get_UpdateTextFromValue() -> __il::Gc<crate::System::Action>;
            virtual(16) fn get_UpdateValueFromText() -> __il::Gc<crate::System::Action>;
            virtual(32) fn get_autoCorrection() -> bool;
            virtual(36) fn get_hideMobileInput() -> bool;
            virtual(30) fn get_hidePlaceholderOnFocus() -> bool;
            virtual(34) fn get_hideSoftKeyboard() -> bool;
            virtual(8) fn get_isDelayed() -> bool;
            virtual(28) fn get_isPassword() -> bool;
            virtual(2) fn get_isReadOnly() -> bool;
            virtual(39) fn get_keyboardType() -> crate::UnityEngine::TouchScreenKeyboardType;
            virtual(26) fn get_maskChar() -> __il::Il2CppChar;
            virtual(4) fn get_maxLength() -> i32;
            virtual(0) fn get_multiline() -> bool;
            virtual(6) fn get_placeholder() -> __il::Gc<__il::Il2CppString>;
            virtual(38) fn get_touchScreenKeyboard() -> __il::Gc<crate::UnityEngine::TouchScreenKeyboard>;
            virtual(13) fn set_AcceptCharacter(value: __il::Gc<crate::System::Func_2<__il::Il2CppChar, bool>>);
            virtual(23) fn set_GetDefaultValueType(value: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>>);
            virtual(21) fn set_MoveFocusToCompositeRoot(value: __il::Gc<crate::System::Action>);
            virtual(15) fn set_UpdateScrollOffset(value: __il::Gc<crate::System::Action_1<bool>>);
            virtual(19) fn set_UpdateTextFromValue(value: __il::Gc<crate::System::Action>);
            virtual(17) fn set_UpdateValueFromText(value: __il::Gc<crate::System::Action>);
            virtual(33) fn set_autoCorrection(value: bool);
            virtual(37) fn set_hideMobileInput(value: bool);
            virtual(31) fn set_hidePlaceholderOnFocus(value: bool);
            virtual(35) fn set_hideSoftKeyboard(value: bool);
            virtual(9) fn set_isDelayed(value: bool);
            virtual(29) fn set_isPassword(value: bool);
            virtual(3) fn set_isReadOnly(value: bool);
            virtual(40) fn set_keyboardType(value: crate::UnityEngine::TouchScreenKeyboardType);
            virtual(27) fn set_maskChar(value: __il::Il2CppChar);
            virtual(5) fn set_maxLength(value: i32);
            virtual(1) fn set_multiline(value: bool);
            virtual(7) fn set_placeholder(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
