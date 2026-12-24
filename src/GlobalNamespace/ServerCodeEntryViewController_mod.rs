use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ServerCodeEntryViewController")]
cordl_type! {
    #[il2cpp("", "ServerCodeEntryViewController", feature = "ServerCodeEntryViewController")]
    class ServerCodeEntryViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _uiKeyboard: __il::Gc<crate::HMUI::UIKeyboard>,
            pub _codeInputField: __il::Gc<crate::HMUI::InputFieldView>,
            pub _joinButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _cancelButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<bool, __il::Gc<__il::Il2CppString>>>,
            pub _inputFieldViewChangeBinder: __il::Gc<crate::HMUI::InputFieldViewChangeBinder>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleCancelButtonPressed();
            inst fn HandleInputFieldChanged(obj: __il::Gc<crate::HMUI::InputFieldView>);
            inst fn HandleJoinButtonPressed();
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<bool, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<bool, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
