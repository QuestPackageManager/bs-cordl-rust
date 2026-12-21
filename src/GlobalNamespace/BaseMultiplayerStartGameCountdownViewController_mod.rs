use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BaseMultiplayerStartGameCountdownViewController")]
cordl_type! {
    #[il2cpp("", "BaseMultiplayerStartGameCountdownViewController", feature = "BaseMultiplayerStartGameCountdownViewController")]
    class BaseMultiplayerStartGameCountdownViewController: crate::HMUI::ViewController {
        fields {
            pub _beatmapSelectionView: __il::Gc<crate::GlobalNamespace::BeatmapSelectionView>,
            pub _modifiersSelectionView: __il::Gc<crate::GlobalNamespace::ModifiersSelectionView>,
            pub _spectateToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub playerActiveStateChangedEvent: __il::Gc<crate::System::Action_1<bool>>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn SetLevelGameplaySetupData(levelGameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>);
            virtual(12) fn SetLobbyPlayerData(lobbyPlayerData: __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>);
            inst fn _DidActivate_b__9_0(value: bool) = "<DidActivate>b__9_0";
            inst fn _ctor() = ".ctor";
            inst fn add_playerActiveStateChangedEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn remove_playerActiveStateChangedEvent(value: __il::Gc<crate::System::Action_1<bool>>);
        }
    }
}
