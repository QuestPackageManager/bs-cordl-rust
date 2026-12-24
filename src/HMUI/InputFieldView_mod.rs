use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+InputFieldView")]
cordl_type! {
    #[il2cpp("HMUI", "InputFieldView", feature = "HMUI+InputFieldView")]
    class InputFieldView: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        fields {
            pub _textView: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _textViewCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _blinkingCaret: __il::Gc<crate::HMUI::ImageViewBase>,
            pub _placeholderText: __il::Gc<crate::UnityEngine::GameObject>,
            pub _clearSearchButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _useGlobalKeyboard: bool,
            pub _useSystemKeyboardIfAvailable: bool,
            pub _keyboardPositionOffset: crate::UnityEngine::Vector3,
            pub _useUppercase: bool,
            pub _textLengthLimit: i32,
            pub _caretOffset: f32,
            pub selectionStateDidChangeEvent: __il::Gc<crate::System::Action_1<crate::HMUI::InputFieldView_SelectionState>>,
            pub _selectionState: crate::HMUI::InputFieldView_SelectionState,
            pub _text: __il::Gc<__il::Il2CppString>,
            pub _hasKeyboardAssigned: bool,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _onValueChanged: __il::Gc<crate::HMUI::InputFieldView_InputFieldChanged>,
            pub _blinkWaitYieldInstruction: __il::Gc<crate::UnityEngine::YieldInstruction>,
        }
        consts {
            kBlinkingRate: f32 = 0.4f32;
        }
        types {
            #[cfg(feature = "HMUI+InputFieldView+InputFieldChanged")]
            pub InputFieldChanged = crate::HMUI::InputFieldView_InputFieldChanged;
            #[cfg(feature = "HMUI+InputFieldView+SelectionState")]
            pub SelectionState = crate::HMUI::InputFieldView_SelectionState;
        }
        methods {
            inst fn ActivateKeyboard(keyboard: __il::Gc<crate::HMUI::UIKeyboard>);
            virtual(4) fn Awake();
            inst fn BlinkingCaretCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ClearInput();
            inst fn DeactivateKeyboard(keyboard: __il::Gc<crate::HMUI::UIKeyboard>);
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            inst fn KeyboardDeletePressed();
            inst fn KeyboardKeyPressed(letter: __il::Il2CppChar);
            ctor fn New();
            virtual(8) fn OnDestroy();
            inst fn SetText(value: __il::Gc<__il::Il2CppString>);
            inst fn UpdateCaretPosition();
            inst fn UpdateClearButton();
            inst fn UpdatePlaceholder();
            inst fn _Awake_b__37_0() = "<Awake>b__37_0";
            inst fn _ctor() = ".ctor";
            inst fn add_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::InputFieldView_SelectionState>>);
            inst fn get_keyboardPositionOffset() -> crate::UnityEngine::Vector3;
            inst fn get_onValueChanged() -> __il::Gc<crate::HMUI::InputFieldView_InputFieldChanged>;
            inst fn get_selectionState() -> crate::HMUI::InputFieldView_SelectionState;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_useGlobalKeyboard() -> bool;
            inst fn get_useSystemKeyboardIfAvailable() -> bool;
            inst fn remove_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::InputFieldView_SelectionState>>);
            inst fn set_onValueChanged(value: __il::Gc<crate::HMUI::InputFieldView_InputFieldChanged>);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+InputFieldView+InputFieldChanged")]
cordl_type! {
    #[il2cpp("HMUI", "InputFieldView/InputFieldChanged", feature = "HMUI+InputFieldView+InputFieldChanged")]
    class InputFieldView_InputFieldChanged: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::HMUI::InputFieldView>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+InputFieldView+SelectionState")]
cordl_type! {
    #[il2cpp("HMUI", "InputFieldView/SelectionState")]
    enum InputFieldView_SelectionState: i32 {
        Disabled = 3i32,
        Highlighted = 1i32,
        Normal = 0i32,
        Pressed = 2i32,
        Selected = 4i32,
    }
}
