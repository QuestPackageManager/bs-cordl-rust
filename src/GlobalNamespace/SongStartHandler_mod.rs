use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongStartHandler")]
cordl_type! {
    #[il2cpp("", "SongStartHandler", feature = "SongStartHandler")]
    class SongStartHandler: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub _playersAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>,
            pub _readyPlayers: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _started: bool,
            pub _startTime: i64,
            pub setSongStartSyncTimeEvent: __il::Gc<crate::System::Action_1<i64>>,
        }
        consts {
            kFixedStartDelayMs: i64 = 250i64;
        }
        methods {
            inst fn Dispose();
            inst fn ForceStart(sessionGameId: __il::Gc<__il::Il2CppString>);
            inst fn GetLevelStartTimeOffset();
            inst fn HandleGetGameplaySongReady(user: __il::Gc<__il::Il2CppString>);
            inst fn HandleSetGameplaySongReady(user: __il::Gc<__il::Il2CppString>);
            inst fn HandleSetSongStartTime(user: __il::Gc<__il::Il2CppString>, _cordl_time: i64);
            inst fn Log(message: __il::Gc<__il::Il2CppString>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, playersAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>);
            inst fn StartSong();
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, playersAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>) = ".ctor";
            inst fn add_setSongStartSyncTimeEvent(value: __il::Gc<crate::System::Action_1<i64>>);
            inst fn get_songStartSyncTime() -> i64;
            inst fn remove_setSongStartSyncTimeEvent(value: __il::Gc<crate::System::Action_1<i64>>);
        }
    }
}
