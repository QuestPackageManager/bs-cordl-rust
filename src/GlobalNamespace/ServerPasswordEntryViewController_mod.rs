use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ServerPasswordEntryViewController")]
cordl_type! {
    #[il2cpp("", "ServerPasswordEntryViewController", feature = "ServerPasswordEntryViewController")]
    class ServerPasswordEntryViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _passwordInput: __il::Gc<crate::HMUI::InputFieldView>,
            pub _uiKeyboard: __il::Gc<crate::HMUI::UIKeyboard>,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::INetworkPlayer>, __il::Gc<__il::Il2CppString>>>,
            pub _selectedNetworkPlayer: __il::Gc<crate::GlobalNamespace::INetworkPlayer>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleJoinClicked();
            inst fn HandleUIKeyboardOkButtonWasPressed();
            ctor fn New();
            inst fn Setup(selectedPlayer: __il::Gc<crate::GlobalNamespace::INetworkPlayer>);
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::INetworkPlayer>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::INetworkPlayer>, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
