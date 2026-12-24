use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutSoundEffect")]
cordl_type! {
    #[il2cpp("", "NoteCutSoundEffect", feature = "NoteCutSoundEffect")]
    class NoteCutSoundEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _speedToVolumeCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _badCutSoundEffectAudioClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _badCutVolume: f32,
            pub _goodCutVolume: f32,
            pub _saber: __il::Gc<crate::GlobalNamespace::Saber>,
            pub _noteController: __il::Gc<crate::GlobalNamespace::NoteController>,
            pub _isPlaying: bool,
            pub _volumeMultiplier: f32,
            pub _noteWasCut: bool,
            pub _noteStartedDissolving: bool,
            pub _aheadTime: f32,
            pub _timeToNextNote: f32,
            pub _timeToPrevNote: f32,
            pub _startDSPTime: f64,
            pub _endDSPtime: f64,
            pub _fadeOutStartDSPtime: f64,
            pub _noteMissedTimeOffset: f32,
            pub _beforeCutVolume: f32,
            pub _goodCut: bool,
            pub _pitch: f32,
            pub _badCutRandomSoundPicker: __il::Gc<crate::GlobalNamespace::RandomObjectPicker_1<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _handleWrongSaberTypeAsGood: bool,
            pub _ignoreSaberSpeed: bool,
            pub _ignoreBadCuts: bool,
            pub _didFinishEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteCutSoundEffectDidFinishEvent>>>,
        }
        consts {
            kEndFadeLength: f32 = 0.01f32;
            kEndOverlap: f32 = 100.01f32;
            kMaxPitch: f32 = 1.2f32;
            kMaxTailPriority: i32 = 255i32;
            kMinPitch: f32 = 0.9f32;
            kMinTailPriority: i32 = 129i32;
            kScheduledPriority: i32 = 128i32;
            kTailStartTimeSec: f32 = 0.2f32;
        }
        types {
            #[cfg(feature = "NoteCutSoundEffect+Pool")]
            pub Pool = crate::GlobalNamespace::NoteCutSoundEffect_Pool;
        }
        methods {
            inst fn Awake();
            inst fn ComputeDSPTimes(noteDSPTime: f64, aheadTime: f32, timeToPrevNote: f32, timeToNextNote: f32);
            inst fn Init(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteDSPTime: f64, aheadTime: f32, missedTimeOffset: f32, timeToPrevNote: f32, timeToNextNote: f32, saber: __il::Gc<crate::GlobalNamespace::Saber>, handleWrongSaberTypeAsGood: bool, volumeMultiplier: f32, ignoreSaberSpeed: bool, ignoreBadCuts: bool);
            ctor fn New();
            inst fn NoteDidStartDissolving(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
            inst fn NoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn OnLateUpdate();
            inst fn Start();
            inst fn StopPlayingAndFinish();
            inst fn UpdateTailPriority(dspTime: f64, tailStartDSPTime: f64);
            inst fn _ctor() = ".ctor";
            inst fn get_didFinishEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteCutSoundEffectDidFinishEvent>>>;
            inst fn get_time() -> f32;
            inst fn get_volumeMultiplier() -> f32;
            inst fn set_volumeMultiplier(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_NoteCutSoundEffect+Pool")]
cordl_type! {
    #[il2cpp("", "NoteCutSoundEffect/Pool", feature = "NoteCutSoundEffect+Pool")]
    class NoteCutSoundEffect_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::NoteCutSoundEffect>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
