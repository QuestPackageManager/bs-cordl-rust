use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SceneStartHandler")]
cordl_type! {
    #[il2cpp("", "SceneStartHandler", feature = "SceneStartHandler")]
    class SceneStartHandler: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub _playersAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>,
            pub _readyPlayers: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _playersSpecificSettings: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>,
            pub _started: bool,
            pub _sessionGameId: __il::Gc<__il::Il2CppString>,
            pub sceneSetupDidFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub sceneSetupDidReceiveTooLateEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn AddPlayerSpecificSettingsToDictionary(playerSpecificSettingsNetSerializable: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>);
            inst fn CreatePlayersSpecificSettingsAtGameStartData() -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>;
            inst fn Dispose();
            inst fn ForceStart();
            inst fn GetSceneLoadStatus();
            inst fn HandleGetGameplaySceneReady(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleSetGameplaySceneReady(userId: __il::Gc<__il::Il2CppString>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>);
            inst fn HandleSetGameplaySceneSyncFinished(userId: __il::Gc<__il::Il2CppString>, playersAtGameStart: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, sessionId: __il::Gc<__il::Il2CppString>);
            inst fn HandleSetPlayerDidConnectLate(userId: __il::Gc<__il::Il2CppString>, failedUserId: __il::Gc<__il::Il2CppString>, playersAtGameStart: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, sessionId: __il::Gc<__il::Il2CppString>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, playersAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>);
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, playersAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>) = ".ctor";
            inst fn add_sceneSetupDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_sceneSetupDidReceiveTooLateEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_sceneSetupDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_sceneSetupDidReceiveTooLateEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
