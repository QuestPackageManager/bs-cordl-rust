use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerSongTimeSyncController")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerSongTimeSyncController", feature = "MultiplayerConnectedPlayerSongTimeSyncController")]
    class MultiplayerConnectedPlayerSongTimeSyncController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IAudioTimeSource,
        }
        fields {
            pub _audioSyncLerpSpeed: f32,
            pub _forcedSyncDeltaTime: f32,
            pub _startSyncDeltaTime: f32,
            pub _stopSyncDeltaTime: f32,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _initData: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerSongTimeSyncController_InitData>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _songTime_k__BackingField: f32,
            pub _lastFrameDeltaSongTime_k__BackingField: f32,
            pub _timeScale: f32,
            pub _startSongSyncTime: i64,
            pub _fixingAudioSyncError: bool,
            pub _isReady: bool,
        }
        types {
            #[cfg(feature = "MultiplayerConnectedPlayerSongTimeSyncController+InitData")]
            pub InitData = crate::GlobalNamespace::MultiplayerConnectedPlayerSongTimeSyncController_InitData;
        }
        methods {
            ctor fn New();
            inst fn SetConnectedPlayerSongTime(syncTime: i64, songTime: f32);
            inst fn Start();
            inst fn StartSong(songStartSyncTime: i64);
            inst fn StopSong();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_isReady() -> bool;
            inst fn get_lastFrameDeltaSongTime() -> f32;
            inst fn get_songEndTime() -> f32;
            inst fn get_songLength() -> f32;
            inst fn get_songTime() -> f32;
            inst fn get_state() -> crate::GlobalNamespace::IAudioTimeSource_State;
            inst fn get_timeScale() -> f32;
            inst fn set_lastFrameDeltaSongTime(value: f32);
            inst fn set_songTime(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerSongTimeSyncController+InitData")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerSongTimeSyncController/InitData", feature = "MultiplayerConnectedPlayerSongTimeSyncController+InitData")]
    class MultiplayerConnectedPlayerSongTimeSyncController_InitData: __il::Il2CppObject {
        fields {
            pub startSongTime: f32,
            pub songTimeOffset: f32,
            pub timeScale: f32,
        }
        methods {
            ctor fn New(startSongTime: f32, songTimeOffset: f32, timeScale: f32);
            inst fn _ctor(startSongTime: f32, songTimeOffset: f32, timeScale: f32) = ".ctor";
        }
    }
}
