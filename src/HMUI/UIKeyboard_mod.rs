use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+UIKeyboard")]
cordl_type! {
    #[il2cpp("HMUI", "UIKeyboard", feature = "HMUI+UIKeyboard")]
    class UIKeyboard: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _startsCapsLockState: crate::HMUI::CapsLockState,
            pub _allowAtRuntime: bool,
            pub okButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub keyWasPressedEvent: __il::Gc<crate::System::Action_1<__il::Il2CppChar>>,
            pub deleteButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub capsLockStateChangedEvent: __il::Gc<crate::System::Action_1<crate::HMUI::CapsLockState>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _capsLockState: crate::HMUI::CapsLockState,
            pub _capsLockUppercaseOnceTime: f32,
            pub _letterBtnTexts: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TextMeshProUGUI>>>,
        }
        consts {
            kCapsLockPressWindowToToggleUppercase: f32 = 0.2f32;
        }
        methods {
            inst fn Awake();
            inst fn HandleCapsLockPressed();
            inst fn HandleKeyPress(keyCode: crate::UnityEngine::KeyCode);
            inst fn HasFontStyle(text: __il::Gc<crate::TMPro::TextMeshProUGUI>, style: crate::TMPro::FontStyles) -> bool;
            ctor fn New();
            inst fn OnEnable();
            inst fn SetCapsLockState(newState: crate::HMUI::CapsLockState);
            inst fn SetKeyboardCapitalization(capitalize: bool);
            inst fn Update();
            inst fn _Awake_b__24_0() = "<Awake>b__24_0";
            inst fn _Awake_b__24_1() = "<Awake>b__24_1";
            inst fn _Awake_b__24_2() = "<Awake>b__24_2";
            inst fn _ctor() = ".ctor";
            inst fn add_capsLockStateChangedEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::CapsLockState>>);
            inst fn add_deleteButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_keyWasPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Il2CppChar>>);
            inst fn add_okButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_capsLockState() -> crate::HMUI::CapsLockState;
            inst fn get_shouldCapitalize() -> bool;
            inst fn remove_capsLockStateChangedEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::CapsLockState>>);
            inst fn remove_deleteButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_keyWasPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Il2CppChar>>);
            inst fn remove_okButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
