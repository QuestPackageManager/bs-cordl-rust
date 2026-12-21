use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbyStateDataModel")]
cordl_type! {
    #[il2cpp("", "LobbyStateDataModel", feature = "LobbyStateDataModel")]
    class LobbyStateDataModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILobbyStateDataModel,
            crate::System::IDisposable,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _unifiedNetworkPlayerModel: __il::Gc<crate::GlobalNamespace::IUnifiedNetworkPlayerModel>,
            pub _connectedPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub _connectedPlayersById: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub _configuration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub playerConnectedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub playerDisconnectedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
        }
        methods {
            inst fn Activate();
            inst fn Deactivate();
            inst fn Dispose();
            inst fn GetPlayerById(userId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::IConnectedPlayer>;
            inst fn HandleMultiplayerSessionManagerPlayerConnected(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn HandleMultiplayerSessionManagerPlayerDisconnected(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn add_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn get_connectedPlayers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>;
            inst fn get_isConnected() -> bool;
            inst fn get_localPlayer() -> __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>;
            inst fn get_rawConnectedPlayers() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>;
            inst fn remove_playerConnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn remove_playerDisconnectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
        }
    }
}
