use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongPreviewPlayer")]
cordl_type! {
    #[il2cpp("", "SongPreviewPlayer", feature = "SongPreviewPlayer")]
    class SongPreviewPlayer: crate::GlobalNamespace::AudioPlayerBase {
        fields {
            pub _channelsCount: i32,
            pub _audioSourcePrefab: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _defaultAudioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _volume: f32,
            pub _crossFadeToAnotherSongSpeed: f32,
            pub _crossFadeToDefaultSpeed: f32,
            pub _fadeInSpeed: f32,
            pub _defaultAudioSourceParams: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer_AudioSourceParams>,
            pub _othersAudioSourceParams: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer_AudioSourceParams>,
            pub _initData: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer_InitData>,
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
            pub _audioSourceControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SongPreviewPlayer_AudioSourceVolumeController>>>,
            pub _activeChannel: i32,
            pub _timeToDefaultAudioTransition: f32,
            pub _transitionAfterDelay: bool,
            pub _volumeScale: f32,
            pub _fadeSpeed: f32,
            pub _ambientVolumeScale: f32,
            pub _isActiveChannelPaused: bool,
            pub _channelToFadeOutCallbackDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Action>>>,
        }
        types {
            #[cfg(feature = "SongPreviewPlayer+AudioSourceParams")]
            pub AudioSourceParams = crate::GlobalNamespace::SongPreviewPlayer_AudioSourceParams;
            #[cfg(feature = "SongPreviewPlayer+AudioSourceVolumeController")]
            pub AudioSourceVolumeController = crate::GlobalNamespace::SongPreviewPlayer_AudioSourceVolumeController;
            #[cfg(feature = "SongPreviewPlayer+InitData")]
            pub InitData = crate::GlobalNamespace::SongPreviewPlayer_InitData;
        }
        methods {
            inst fn Awake();
            inst fn CrossFadeAfterDelayCoroutine(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn CrossfadeToDefault();
            inst fn CrossfadeToNewDefault(audioClip: __il::Gc<crate::UnityEngine::AudioClip>);
            inst fn CrossfadeTo_Action0(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, musicVolume: f32, startTime: f32, duration: f32, onFadeOutCallback: __il::Gc<crate::System::Action>) = "CrossfadeTo";
            inst fn CrossfadeTo__cordl_bool_Action1(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, musicVolume: f32, startTime: f32, duration: f32, isDefault: bool, onFadeOutCallback: __il::Gc<crate::System::Action>) = "CrossfadeTo";
            virtual(5) fn FadeOut(duration: f32);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            virtual(6) fn PauseCurrentChannel();
            inst fn ReportChannelDidFadeOut(channel: i32);
            inst fn Start();
            inst fn StopCurrentChannel();
            virtual(7) fn UnPauseCurrentChannel();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_activeAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
            inst fn get_defaultAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
        }
    }
}
#[cfg(feature = "cordl_class_SongPreviewPlayer+AudioSourceParams")]
cordl_type! {
    #[il2cpp("", "SongPreviewPlayer/AudioSourceParams", feature = "SongPreviewPlayer+AudioSourceParams")]
    class SongPreviewPlayer_AudioSourceParams: __il::Il2CppObject {
        fields {
            pub _position: crate::UnityEngine::Vector3,
            pub _reverbZoneMix: f32,
            pub _spatialBlend: f32,
            pub _spread: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_reverbZoneMix() -> f32;
            inst fn get_spatialBlend() -> f32;
            inst fn get_spread() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_SongPreviewPlayer+AudioSourceVolumeController")]
cordl_type! {
    #[il2cpp("", "SongPreviewPlayer/AudioSourceVolumeController", feature = "SongPreviewPlayer+AudioSourceVolumeController")]
    class SongPreviewPlayer_AudioSourceVolumeController: __il::Il2CppObject {
        fields {
            pub audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _maxVolume_k__BackingField: f32,
            pub _volume: f32,
        }
        methods {
            ctor fn New(audioSource: __il::Gc<crate::UnityEngine::AudioSource>);
            inst fn _ctor(audioSource: __il::Gc<crate::UnityEngine::AudioSource>) = ".ctor";
            inst fn get_maxVolume() -> f32;
            inst fn get_volume() -> f32;
            inst fn set_maxVolume(value: f32);
            inst fn set_volume(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_SongPreviewPlayer+InitData")]
cordl_type! {
    #[il2cpp("", "SongPreviewPlayer/InitData", feature = "SongPreviewPlayer+InitData")]
    class SongPreviewPlayer_InitData: __il::Il2CppObject {
        fields {
            pub ambientVolumeScale: f32,
        }
        methods {
            ctor fn New(ambientVolumeScale: f32);
            inst fn _ctor(ambientVolumeScale: f32) = ".ctor";
        }
    }
}
