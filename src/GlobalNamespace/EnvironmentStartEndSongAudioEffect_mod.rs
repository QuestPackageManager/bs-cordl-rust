use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentStartEndSongAudioEffect")]
cordl_type! {
    #[il2cpp("", "EnvironmentStartEndSongAudioEffect", feature = "EnvironmentStartEndSongAudioEffect")]
    class EnvironmentStartEndSongAudioEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _playStartSongForNonZeroStartSongTime: bool,
            pub _songFinishedAheadTime: f32,
            pub _songStartAudioClipVolume: f32,
            pub _songFinishedAudioClipVolume: f32,
            pub _songFailedAudioClipVolume: f32,
            pub _songStartAudioClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _songFinishedAudioClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _songFailedAudioClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _levelEndActions: __il::Gc<crate::GlobalNamespace::ILevelEndActions>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub _audioEffectsPlayer: __il::Gc<crate::GlobalNamespace::EnvironmentAudioEffectsPlayer>,
            pub _environmentContext: crate::GlobalNamespace::EnvironmentContext,
            pub _songFinishedPlayed: bool,
            pub _isWaitingToPlayStartAudio: bool,
        }
        consts {
            kSmallSongTime: f32 = 0.5f32;
        }
        methods {
            inst fn HandleGamePauseDidPause();
            inst fn HandleGamePauseDidResume();
            inst fn HandleLevelFailed();
            inst fn LevelWillFinishWithinAheadTime();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
