use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JoiningLobbyViewController")]
cordl_type! {
    #[il2cpp("", "JoiningLobbyViewController", feature = "JoiningLobbyViewController")]
    class JoiningLobbyViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _cancelJoiningButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _loadingControl: __il::Gc<crate::GlobalNamespace::LoadingControl>,
            pub _text: __il::Gc<__il::Il2CppString>,
            pub didCancelEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HideLoading();
            inst fn Init(text: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn _DidActivate_b__8_0() = "<DidActivate>b__8_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didCancelEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didCancelEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
