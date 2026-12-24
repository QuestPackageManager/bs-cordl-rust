use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UIKeyboardManager")]
cordl_type! {
    #[il2cpp("", "UIKeyboardManager", feature = "UIKeyboardManager")]
    class UIKeyboardManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _uiKeyboard: __il::Gc<crate::HMUI::UIKeyboard>,
            pub _keyboardModalView: __il::Gc<crate::HMUI::ModalViewBase>,
            pub _keyboardContainerTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _parentContainerTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _vrInputModule: __il::Gc<crate::GlobalNamespace::IVRInputModule>,
            pub _selectedInput: __il::Gc<crate::HMUI::InputFieldView>,
            pub systemKeyboard: __il::Gc<crate::UnityEngine::TouchScreenKeyboard>,
        }
        consts {
            kKeyboardTopOffset: f32 = 5f32;
        }
        methods {
            inst fn CloseKeyboard();
            inst fn HandleKeyboardOkButton();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OpenKeyboardFor(input: __il::Gc<crate::HMUI::InputFieldView>);
            inst fn ProcessMousePress(currentOverGo: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn ShouldCloseKeyboard(root: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            inst fn Start();
            inst fn SummonSystemKeyboardAndWaitForResponse(input: __il::Gc<crate::HMUI::InputFieldView>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn TransferKeyboardTo(nextInput: __il::Gc<crate::HMUI::InputFieldView>);
            inst fn _ctor() = ".ctor";
            inst fn get_keyboard() -> __il::Gc<crate::HMUI::UIKeyboard>;
        }
    }
}
