use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioTimeSyncController")]
cordl_type! {
    #[il2cpp("", "AudioTimeSyncController", feature = "AudioTimeSyncController")]
    class AudioTimeSyncController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IAudioTimeSource,
        }
        fields {
            pub _audioSyncLerpSpeed: f32,
            pub _forcedSyncDeltaTime: f32,
            pub _startSyncDeltaTime: f32,
            pub _stopSyncDeltaTime: f32,
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _initData: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController_InitData>,
            pub _dspTimeProvider: __il::Gc<crate::GlobalNamespace::IDspTimeProvider>,
            pub forcedNoAudioSync: bool,
            pub stateChangedEvent: __il::Gc<crate::System::Action>,
            pub _audioLatency: f32,
            pub _fixingAudioSyncError: bool,
            pub _audioStartTimeOffsetSinceStart: f32,
            pub _playbackLoopIndex: i32,
            pub _prevAudioSamplePos: i32,
            pub _startSongTime: f32,
            pub _songTimeOffset: f32,
            pub _audioStarted: bool,
            pub _timeScale: f32,
            pub _songTime: f32,
            pub _dspTimeOffset: f64,
            pub _state: crate::GlobalNamespace::IAudioTimeSource_State,
            pub _songLoadingStarted: bool,
            pub _canStartSong: bool,
            pub _isReady: bool,
            pub _lastFrameDeltaSongTime: f32,
            pub _forceNoAudioSyncOrAudioSyncErrorFixing: bool,
            pub _inBetweenDSPBufferingTimeEstimate: f32,
            pub _failReportCount: i32,
            pub _lastState: crate::GlobalNamespace::IAudioTimeSource_State,
        }
        types {
            #[cfg(feature = "AudioTimeSyncController+InitData")]
            pub InitData = crate::GlobalNamespace::AudioTimeSyncController_InitData;
        }
        methods {
            inst fn Awake();
            inst fn HandleAudioConfigurationChanged(deviceWasChanged: bool);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Pause();
            inst fn Resume();
            inst fn SeekTo(startTimeOffset: f32);
            inst fn SetTimeScale(timeScale: f32);
            inst fn Start();
            inst fn StartSong(startTimeOffset: f32);
            inst fn StopSong();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn _get_waitUntilAudioIsLoaded_b__31_0() -> bool = "<get_waitUntilAudioIsLoaded>b__31_0";
            inst fn add_stateChangedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_audioLatency() -> f32;
            inst fn get_dspTimeOffset() -> f64;
            inst fn get_forceNoAudioSyncOrAudioSyncErrorFixing() -> bool;
            inst fn get_isAudioLoaded() -> bool;
            inst fn get_isReady() -> bool;
            inst fn get_lastFrameDeltaSongTime() -> f32;
            inst fn get_songEndTime() -> f32;
            inst fn get_songFailedToLoad() -> bool;
            inst fn get_songLength() -> f32;
            inst fn get_songTime() -> f32;
            inst fn get_songTimeOffset() -> f32;
            inst fn get_startSongTime() -> f32;
            inst fn get_state() -> crate::GlobalNamespace::IAudioTimeSource_State;
            inst fn get_timeScale() -> f32;
            inst fn get_timeSinceStart() -> f32;
            inst fn get_waitUntilAudioIsLoaded() -> __il::Gc<crate::UnityEngine::WaitUntil>;
            inst fn remove_stateChangedEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_forceNoAudioSyncOrAudioSyncErrorFixing(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_AudioTimeSyncController+InitData")]
cordl_type! {
    #[il2cpp("", "AudioTimeSyncController/InitData", feature = "AudioTimeSyncController+InitData")]
    class AudioTimeSyncController_InitData: __il::Il2CppObject {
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
