use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbyGameStateModel")]
cordl_type! {
    #[il2cpp("", "LobbyGameStateModel", feature = "LobbyGameStateModel")]
    class LobbyGameStateModel: __il::Il2CppObject {
        fields {
            pub gameStateDidChangeEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerGameState>>,
            pub gameStateDidChangeAlwaysSentEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerGameState>>,
            pub _gameState: crate::GlobalNamespace::MultiplayerGameState,
        }
        methods {
            ctor fn New();
            inst fn SetGameStateWithoutNotification(newGameState: crate::GlobalNamespace::MultiplayerGameState);
            inst fn SetGameState_MultiplayerGameState0(newGameState: crate::GlobalNamespace::MultiplayerGameState) = "SetGameState";
            inst fn SetGameState__cordl_bool1(newGameState: crate::GlobalNamespace::MultiplayerGameState, sendNotification: bool) = "SetGameState";
            inst fn _ctor() = ".ctor";
            inst fn add_gameStateDidChangeAlwaysSentEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerGameState>>);
            inst fn add_gameStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerGameState>>);
            inst fn get_gameState() -> crate::GlobalNamespace::MultiplayerGameState;
            inst fn remove_gameStateDidChangeAlwaysSentEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerGameState>>);
            inst fn remove_gameStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerGameState>>);
        }
    }
}
