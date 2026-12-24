use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalInactivePlayerSongSyncController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalInactivePlayerSongSyncController", feature = "MultiplayerLocalInactivePlayerSongSyncController")]
    class MultiplayerLocalInactivePlayerSongSyncController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IStartSeekSongController,
        }
        fields {
            pub _audioSource: __il::Gc<crate::GlobalNamespace::CrossFadeAudioSource>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _initData: __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerSongSyncController_InitData>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub _timeScale: f32,
            pub _startSongTime: f32,
            pub _songTimeOffset: f32,
            pub _songTime: f32,
            pub _songLoadingStarted: bool,
            pub _audioStarted: bool,
            pub _currentObservableIsFailed: bool,
            pub _observable: __il::Gc<crate::GlobalNamespace::IMultiplayerObservable>,
            pub _lastLatencyOffsetTime: i64,
        }
        consts {
            kReSyncThresholdMs: i64 = 50i64;
        }
        types {
            #[cfg(feature = "MultiplayerLocalInactivePlayerSongSyncController+InitData")]
            pub InitData = crate::GlobalNamespace::MultiplayerLocalInactivePlayerSongSyncController_InitData;
        }
        methods {
            inst fn Awake();
            inst fn FollowOffsetSyncTime(observable: __il::Gc<crate::GlobalNamespace::IMultiplayerObservable>, crossFade: bool, forceUpdate: bool);
            inst fn HandleSystemStateChange(eventType: crate::GlobalNamespace::XRSystemEventType);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SeekTo__cordl_bool_f32_1(offsetTime: f32, crossFade: bool, toVolume: f32) = "SeekTo";
            inst fn SeekTo_f32_0(offsetTime: f32) = "SeekTo";
            inst fn Start();
            inst fn StartSong(offsetTime: f32);
            inst fn Update();
            inst fn UpdateOffsetSyncTime(offsetSyncTime: i64, crossFade: bool, forceUpdate: bool);
            inst fn _ctor() = ".ctor";
            inst fn _get_waitUntilIsReadyToStartTheSong_b__7_0() -> bool = "<get_waitUntilIsReadyToStartTheSong>b__7_0";
            inst fn get_isAudioLoaded() -> bool;
            inst fn get_songFailedToLoad() -> bool;
            inst fn get_waitUntilIsReadyToStartTheSong() -> __il::Gc<crate::UnityEngine::WaitUntil>;
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerLocalInactivePlayerSongSyncController+InitData")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalInactivePlayerSongSyncController/InitData", feature = "MultiplayerLocalInactivePlayerSongSyncController+InitData")]
    class MultiplayerLocalInactivePlayerSongSyncController_InitData: __il::Il2CppObject {
        fields {
            pub audioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub startSongTime: f32,
            pub songTimeOffset: f32,
            pub timeScale: f32,
        }
        methods {
            ctor fn New(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, startSongTime: f32, songTimeOffset: f32, timeScale: f32);
            inst fn _ctor(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, startSongTime: f32, songTimeOffset: f32, timeScale: f32) = ".ctor";
        }
    }
}
