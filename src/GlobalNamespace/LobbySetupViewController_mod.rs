use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbySetupViewController")]
cordl_type! {
    #[il2cpp("", "LobbySetupViewController", feature = "LobbySetupViewController")]
    class LobbySetupViewController: crate::HMUI::ViewController {
        fields {
            pub _startGameReadyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _cancelGameUnreadyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _startReadyText: __il::Gc<crate::BGLib::Polyglot::LocalizedTextMeshProUGUI>,
            pub _cancelUnreadyText: __il::Gc<crate::BGLib::Polyglot::LocalizedTextMeshProUGUI>,
            pub _serverSettings: __il::Gc<crate::GlobalNamespace::GameServersFilterText>,
            pub _suggestionHeader: __il::Gc<crate::UnityEngine::GameObject>,
            pub _beatmapSelectionView: __il::Gc<crate::GlobalNamespace::EditableBeatmapSelectionView>,
            pub _modifiersSelectionView: __il::Gc<crate::GlobalNamespace::EditableModifiersSelectionView>,
            pub _cantStartGameHoverHint: __il::Gc<crate::HMUI::HoverHint>,
            pub _playerMissingLevelHoverHintWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _playersMissingLevelHoverHint: __il::Gc<crate::HMUI::HoverHint>,
            pub _spectatorWarningTextWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub selectBeatmapEvent: __il::Gc<crate::System::Action>,
            pub selectModifiersEvent: __il::Gc<crate::System::Action>,
            pub startGameOrReadyEvent: __il::Gc<crate::System::Action>,
            pub cancelGameOrUnreadyEvent: __il::Gc<crate::System::Action>,
            pub clearSuggestedBeatmapEvent: __il::Gc<crate::System::Action>,
            pub clearSuggestedModifiersEvent: __il::Gc<crate::System::Action>,
            pub _isPartyOwner: bool,
            pub _isQuickStart: bool,
        }
        consts {
            kCancelTextKey: &'static str = "BUTTON_CANCEL";
            kReadyTextKey: &'static str = "LOBBY_READY";
            kRetryTextKey: &'static str = "BUTTON_RETRY";
            kStartTextKey: &'static str = "LOBBY_START_GAME";
            kUnreadyTextKey: &'static str = "BUTTON_UNREADY";
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn SetLobbyPlayerData(lobbyPlayerData: __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>);
            inst fn SetLobbyState(lobbyState: crate::GlobalNamespace::MultiplayerLobbyState);
            inst fn SetPlayerActiveState(isActive: bool);
            inst fn SetPlayersMissingLevelText(playersMissingLevelText: __il::Gc<__il::Il2CppString>);
            inst fn SetReadyButtonActive(active: bool);
            inst fn SetStartGameEnabled(cannotStartGameReason: crate::GlobalNamespace::CannotStartGameReason);
            inst fn Setup(selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, isPartyOwner: bool, allowSongSelection: bool, allowModifierSelection: bool, isManaged: bool, isQuickStart: bool);
            inst fn _DidActivate_b__44_0() = "<DidActivate>b__44_0";
            inst fn _DidActivate_b__44_1() = "<DidActivate>b__44_1";
            inst fn _DidActivate_b__44_2() = "<DidActivate>b__44_2";
            inst fn _DidActivate_b__44_3() = "<DidActivate>b__44_3";
            inst fn _DidActivate_b__44_4() = "<DidActivate>b__44_4";
            inst fn _DidActivate_b__44_5() = "<DidActivate>b__44_5";
            inst fn _ctor() = ".ctor";
            inst fn add_cancelGameOrUnreadyEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_clearSuggestedBeatmapEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_clearSuggestedModifiersEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_selectBeatmapEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_selectModifiersEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_startGameOrReadyEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_cancelGameOrUnreadyEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_clearSuggestedBeatmapEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_clearSuggestedModifiersEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_selectBeatmapEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_selectModifiersEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_startGameOrReadyEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
