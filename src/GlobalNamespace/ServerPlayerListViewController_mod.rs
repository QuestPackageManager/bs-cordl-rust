use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ServerPlayerListViewController")]
cordl_type! {
    #[il2cpp("", "ServerPlayerListViewController", feature = "ServerPlayerListViewController")]
    class ServerPlayerListViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _gameServerPlayersTableView: __il::Gc<crate::GlobalNamespace::GameServerPlayersTableView>,
            pub _invitePlayerButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _cantInvitePlayerHoverHint: __il::Gc<crate::HMUI::HoverHint>,
            pub _invitePlatformHandler: __il::Gc<crate::GlobalNamespace::IInvitePlatformHandler>,
            pub _lobbyPlayersDataModel: __il::Gc<crate::GlobalNamespace::ILobbyPlayersDataModel>,
            pub _lobbyStateDataModel: __il::Gc<crate::GlobalNamespace::ILobbyStateDataModel>,
            pub _lobbyPlayerPermissionsModel: __il::Gc<crate::GlobalNamespace::LobbyPlayerPermissionsModel>,
            pub _lobbyGameStateController: __il::Gc<crate::GlobalNamespace::ILobbyGameStateController>,
            pub selectSuggestedBeatmapEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapKey>>,
            pub selectSuggestedGameplayModifiersEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::GameplayModifiers>>>,
            pub kickPlayerEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub didOpenInvitePanelEvent: __il::Gc<crate::System::Action>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleKickPlayer(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleLobbyGameStateControllerLobbyStateChanged(_cordl__: crate::GlobalNamespace::MultiplayerLobbyState);
            inst fn HandleLobbyPlayerPermissionChanged();
            inst fn HandleLobbyPlayersDataDidChange(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleOpenPlatformInvitePanel();
            inst fn HandleSelectSuggestedGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn HandleSelectSuggestedLevel(beatmapKey: crate::GlobalNamespace::BeatmapKey);
            ctor fn New();
            inst fn SetDataToTable();
            inst fn TrySetInviteButtonEnabled();
            inst fn _ctor() = ".ctor";
            inst fn add_didOpenInvitePanelEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_kickPlayerEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_selectSuggestedBeatmapEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapKey>>);
            inst fn add_selectSuggestedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            inst fn remove_didOpenInvitePanelEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_kickPlayerEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_selectSuggestedBeatmapEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapKey>>);
            inst fn remove_selectSuggestedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
        }
    }
}
