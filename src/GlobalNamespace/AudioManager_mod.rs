use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioManager")]
cordl_type! {
    #[il2cpp("", "AudioManager", feature = "AudioManager")]
    class AudioManager: __il::Il2CppObject {
        fields {
            pub _audioManagerConfig: __il::Gc<crate::GlobalNamespace::AudioManagerConfigSO>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _audioMixer: __il::Gc<crate::UnityEngine::Audio::AudioMixer>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _fadeCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub _mainVolumeFade: f32,
            pub _mainVolume: f32,
            pub _musicPitch: f32,
            pub _musicSpeed: f32,
            pub _musicVolume: f32,
            pub _musicVolumeOffset: f32,
            pub _sfxVolumeOffset: f32,
            pub _sfxVolume: f32,
            pub _sfxEnabled: bool,
        }
        consts {
            kDefaultMusicVolume: f32 = -4f32;
            kMainVolume: &'static str = "MainVolume";
            kMaxAudioGain: f32 = 20f32;
            kMinAudioGain: f32 = -80f32;
            kMusicPitch: &'static str = "MusicPitch";
            kMusicPitchShifterWet: &'static str = "MusicPitchShifterWet";
            kMusicSpeed: &'static str = "MusicSpeed";
            kMusicVolume: &'static str = "MusicVolume";
            kPreferredSpatializerPluginName: &'static str = "Microsoft Spatializer";
            kSfxVolume: &'static str = "SFXVolume";
        }
        types {
            #[cfg(feature = "AudioManager+AudioFadeType")]
            pub AudioFadeType = crate::GlobalNamespace::AudioManager_AudioFadeType;
        }
        methods {
            inst fn FadeMainVolume(fadeType: crate::GlobalNamespace::AudioManager_AudioFadeType, duration: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(1) fn Finalize();
            ctor fn New(audioManagerConfig: __il::Gc<crate::GlobalNamespace::AudioManagerConfigSO>, gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>, coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>);
            inst fn OnResetAudio();
            inst fn StartMainVolumeFade(fadeType: crate::GlobalNamespace::AudioManager_AudioFadeType, duration: f32);
            inst fn UpdateMainVolume();
            inst fn UpdateMusicPitch();
            inst fn UpdateMusicSpeed();
            inst fn UpdateMusicVolume();
            inst fn UpdateSfxVolume();
            inst fn _ctor(audioManagerConfig: __il::Gc<crate::GlobalNamespace::AudioManagerConfigSO>, gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>, coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>) = ".ctor";
            inst fn get_mainVolume() -> f32;
            inst fn get_mainVolumeFade() -> f32;
            inst fn get_sfxEnabled() -> bool;
            inst fn get_sfxLatency() -> f32;
            inst fn get_sfxVolume() -> f32;
            inst fn set_mainVolume(value: f32);
            inst fn set_musicPitch(value: f32);
            inst fn set_musicSpeed(value: f32);
            inst fn set_musicVolume(value: f32);
            inst fn set_sfxEnabled(value: bool);
            inst fn set_sfxVolume(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_AudioManager+AudioFadeType")]
cordl_type! {
    #[il2cpp("", "AudioManager/AudioFadeType")]
    enum AudioManager_AudioFadeType: i32 {
        FadeIn = 0i32,
        FadeOut = 1i32,
    }
}
