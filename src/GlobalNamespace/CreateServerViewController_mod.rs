use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CreateServerViewController")]
cordl_type! {
    #[il2cpp("", "CreateServerViewController", feature = "CreateServerViewController")]
    class CreateServerViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _createServerButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _cancelCreateServerButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _createServerFormController: __il::Gc<crate::GlobalNamespace::CreateServerFormController>,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<bool, crate::GlobalNamespace::CreateServerFormData>>,
            pub _multiplayerModeSettings: __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>,
        }
        methods {
            inst fn ApplyAndGetData() -> crate::GlobalNamespace::CreateServerFormData;
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn Setup(multiplayerModeSettings: __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>);
            inst fn _DidActivate_b__10_0() = "<DidActivate>b__10_0";
            inst fn _DidActivate_b__10_1() = "<DidActivate>b__10_1";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<bool, crate::GlobalNamespace::CreateServerFormData>>);
            inst fn get_multiplayerModeSettings() -> __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>;
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<bool, crate::GlobalNamespace::CreateServerFormData>>);
        }
    }
}
