use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRTextEntryController")]
cordl_type! {
    #[il2cpp("", "VRTextEntryController", feature = "VRTextEntryController")]
    class VRTextEntryController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _uiKeyboard: __il::Gc<crate::GlobalNamespace::UIKeyboard>,
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _cursorText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _maxLength: i32,
            pub _allowBlank: bool,
            pub textDidChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub okButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub cancelButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub _stopBlinkingCursor: bool,
        }
        methods {
            inst fn Awake();
            inst fn BlinkCursor() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn HandleUIKeyboardDeleteButtonWasPressed();
            inst fn HandleUIKeyboardTextKeyWasPressed(key: __il::Il2CppChar);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _Awake_b__20_0() = "<Awake>b__20_0";
            inst fn _Awake_b__20_1() = "<Awake>b__20_1";
            inst fn _ctor() = ".ctor";
            inst fn add_cancelButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_okButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_textDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_cancelButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_okButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_textDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_hideCancelButton(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
