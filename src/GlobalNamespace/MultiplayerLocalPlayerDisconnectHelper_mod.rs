use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalPlayerDisconnectHelper")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalPlayerDisconnectHelper", feature = "MultiplayerLocalPlayerDisconnectHelper")]
    class MultiplayerLocalPlayerDisconnectHelper: __il::Il2CppObject {
        fields {
            pub _gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub _multiplayerLevelEndActions: __il::Gc<crate::GlobalNamespace::IMultiplayerLevelEndActionsListener>,
            pub _lobbyPlayerPermissionsModel: __il::Gc<crate::GlobalNamespace::LobbyPlayerPermissionsModel>,
        }
        consts {
            kDisconnectLabel: &'static str = "BUTTON_DISCONNECT";
            kEndGameLabel: &'static str = "BUTTON_END_GAME";
        }
        methods {
            inst fn Disconnect(playerLevelEndState: crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            ctor fn New();
            inst fn ResolveDisconnectButtonString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
