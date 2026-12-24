use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRVirtualKeyboardInputFieldTextHandler")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboardInputFieldTextHandler", feature = "OVRVirtualKeyboardInputFieldTextHandler")]
    class OVRVirtualKeyboardInputFieldTextHandler: crate::GlobalNamespace::OVRVirtualKeyboard_AbstractTextHandler, marker = UnityObject {
        fields {
            pub inputField: __il::Gc<crate::UnityEngine::UI::InputField>,
            pub _isSelected: bool,
            pub _OnTextChanged_k__BackingField: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(19) fn AppendText(s: __il::Gc<__il::Il2CppString>);
            virtual(20) fn ApplyBackspace();
            virtual(21) fn MoveTextEnd();
            ctor fn New();
            inst fn ProxyOnValueChanged(arg0: __il::Gc<__il::Il2CppString>);
            inst fn Start();
            virtual(18) fn Submit();
            inst fn _ctor() = ".ctor";
            inst fn get_InputField() -> __il::Gc<crate::UnityEngine::UI::InputField>;
            virtual(17) fn get_IsFocused() -> bool;
            virtual(13) fn get_OnTextChanged() -> __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>;
            virtual(16) fn get_SubmitOnEnter() -> bool;
            virtual(15) fn get_Text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_InputField(value: __il::Gc<crate::UnityEngine::UI::InputField>);
            virtual(14) fn set_OnTextChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
