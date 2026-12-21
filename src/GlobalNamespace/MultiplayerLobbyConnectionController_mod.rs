use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyConnectionController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyConnectionController", feature = "MultiplayerLobbyConnectionController")]
    class MultiplayerLobbyConnectionController: __il::Il2CppObject {
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _unifiedNetworkPlayerModel: __il::Gc<crate::GlobalNamespace::IUnifiedNetworkPlayerModel>,
            pub connectionSuccessEvent: __il::Gc<crate::System::Action>,
            pub connectionFailedEvent: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionType, crate::GlobalNamespace::ConnectionFailedReason>>,
            pub _connectionState_k__BackingField: crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionState,
            pub _connectionType_k__BackingField: crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionType,
            pub _connectionFailedReason_k__BackingField: crate::GlobalNamespace::ConnectionFailedReason,
            pub _partyConfig: __il::Gc<crate::GlobalNamespace::UnifiedNetworkPlayerModel_JoinMatchmakingPartyConfig>,
            pub _retryAttemptsLeft: i32,
        }
        types {
            #[cfg(feature = "MultiplayerLobbyConnectionController+LobbyConnectionState")]
            pub LobbyConnectionState = crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionState;
            #[cfg(feature = "MultiplayerLobbyConnectionController+LobbyConnectionType")]
            pub LobbyConnectionType = crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionType;
        }
        methods {
            inst fn ClearCurrentConnection();
            inst fn ConnectToMatchmaking(beatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask, songPackMask: crate::GlobalNamespace::SongPackMask, allowSongSelection: bool);
            inst fn ConnectToParty(serverCode: __il::Gc<__il::Il2CppString>);
            inst fn ConnectToServer(server: __il::Gc<crate::GlobalNamespace::INetworkPlayer>, password: __il::Gc<__il::Il2CppString>);
            inst fn CreateOrConnectToDestinationParty(lobbyDestination: __il::Gc<crate::GlobalNamespace::SelectMultiplayerLobbyDestination>);
            inst fn CreateParty(data: crate::GlobalNamespace::CreateServerFormData);
            inst fn HandleMultiplayerSessionManagerConnected();
            inst fn HandleMultiplayerSessionManagerConnectionFailed(reason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn HandleMultiplayerSessionManagerConnectionFailedWithRetry(reason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn LeaveLobby();
            ctor fn New();
            inst fn TryCreatePartyConnection(config: __il::Gc<crate::GlobalNamespace::UnifiedNetworkPlayerModel_JoinMatchmakingPartyConfig>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn add_connectionFailedEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionType, crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn add_connectionSuccessEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_connectionFailedReason() -> crate::GlobalNamespace::ConnectionFailedReason;
            inst fn get_connectionState() -> crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionState;
            inst fn get_connectionType() -> crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionType;
            inst fn remove_connectionFailedEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionType, crate::GlobalNamespace::ConnectionFailedReason>>);
            inst fn remove_connectionSuccessEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_connectionFailedReason(value: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn set_connectionState(value: crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionState);
            inst fn set_connectionType(value: crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionType);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerLobbyConnectionController+LobbyConnectionState")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyConnectionController/LobbyConnectionState")]
    enum MultiplayerLobbyConnectionController_LobbyConnectionState: i32 {
        Connected = 2i32,
        Connecting = 1i32,
        ConnectionFailed = 3i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_MultiplayerLobbyConnectionController+LobbyConnectionType")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyConnectionController/LobbyConnectionType")]
    enum MultiplayerLobbyConnectionController_LobbyConnectionType: i32 {
        None = 0i32,
        PartyClient = 2i32,
        PartyHost = 1i32,
        QuickPlay = 3i32,
    }
}
