use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongStartSyncController")]
cordl_type! {
    #[il2cpp("", "SongStartSyncController", feature = "SongStartSyncController")]
    class SongStartSyncController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub _waitStartTime: f32,
            pub _songStarted: bool,
            pub _startTime: f32,
            pub _sessionGameId: __il::Gc<__il::Il2CppString>,
            pub _songStartHandler: __il::Gc<crate::GlobalNamespace::SongStartHandler>,
            pub syncStartFailedEvent: __il::Gc<crate::System::Action>,
            pub syncStartSuccessEvent: __il::Gc<crate::System::Action_1<i64>>,
            pub syncResumeEvent: __il::Gc<crate::System::Action_1<i64>>,
        }
        consts {
            kAudioLoadTimeout: f32 = 15f32;
        }
        methods {
            inst fn HandleSetSongStartSyncTime(songStartSyncTime: i64);
            ctor fn New();
            inst fn OnApplicationPause(pauseStatus: bool);
            inst fn OnDestroy();
            inst fn Start();
            inst fn StartSong(playersSpecificSettingsAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>, sessionGameId: __il::Gc<__il::Il2CppString>);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_syncResumeEvent(value: __il::Gc<crate::System::Action_1<i64>>);
            inst fn add_syncStartFailedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_syncStartSuccessEvent(value: __il::Gc<crate::System::Action_1<i64>>);
            inst fn get_isSongStarted() -> bool;
            inst fn get_songStartSyncTime() -> i64;
            inst fn remove_syncResumeEvent(value: __il::Gc<crate::System::Action_1<i64>>);
            inst fn remove_syncStartFailedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_syncStartSuccessEvent(value: __il::Gc<crate::System::Action_1<i64>>);
        }
    }
}
