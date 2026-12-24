use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JoinQuickPlayViewController")]
cordl_type! {
    #[il2cpp("", "JoinQuickPlayViewController", feature = "JoinQuickPlayViewController")]
    class JoinQuickPlayViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _beatmapDifficultyDropdown: __il::Gc<crate::GlobalNamespace::BeatmapDifficultyDropdown>,
            pub _songPacksDropdown: __il::Gc<crate::GlobalNamespace::QuickPlaySongPacksDropdown>,
            pub _levelSelectionToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _joinButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _cancelJoinButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<bool>>,
            pub _multiplayerModeSettings: __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>,
        }
        methods {
            inst fn ButtonPressed(success: bool);
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn Setup(quickPlaySetupData: __il::Gc<crate::GlobalNamespace::QuickPlaySetupData>, multiplayerModeSettings: __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>);
            inst fn _DidActivate_b__12_0() = "<DidActivate>b__12_0";
            inst fn _DidActivate_b__12_1() = "<DidActivate>b__12_1";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn get_multiplayerModeSettings() -> __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>;
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<bool>>);
        }
    }
}
