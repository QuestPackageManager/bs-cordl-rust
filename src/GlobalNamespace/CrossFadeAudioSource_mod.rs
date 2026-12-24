use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CrossFadeAudioSource")]
cordl_type! {
    #[il2cpp("", "CrossFadeAudioSource", feature = "CrossFadeAudioSource")]
    class CrossFadeAudioSource: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _duration: f32,
            pub _audioSource1: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _audioSource2: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _audioPitchGainEffect1: __il::Gc<crate::GlobalNamespace::AudioPitchGainEffect>,
            pub _audioPitchGainEffect2: __il::Gc<crate::GlobalNamespace::AudioPitchGainEffect>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _activeAudioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _inactiveAudioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _volumeDownTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _volumeUpTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _activePitchGainEffect: __il::Gc<crate::GlobalNamespace::AudioPitchGainEffect>,
            pub _inactivePitchGainEffect: __il::Gc<crate::GlobalNamespace::AudioPitchGainEffect>,
        }
        methods {
            inst fn Awake();
            inst fn CrossFade(toSongTime: f32, toVolume: f32);
            inst fn InterruptLastPitchGainEffect();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Play();
            inst fn PlayPitchGainEffect(volumeScale: f32);
            inst fn Stop();
            inst fn _Awake_b__21_0(val: f32) = "<Awake>b__21_0";
            inst fn _Awake_b__21_1(val: f32) = "<Awake>b__21_1";
            inst fn _CrossFade_b__25_0(val: f32) = "<CrossFade>b__25_0";
            inst fn _CrossFade_b__25_1(val: f32) = "<CrossFade>b__25_1";
            inst fn _CrossFade_b__25_2() = "<CrossFade>b__25_2";
            inst fn _ctor() = ".ctor";
            inst fn get_clip() -> __il::Gc<crate::UnityEngine::AudioClip>;
            inst fn get_isPlaying() -> bool;
            inst fn set_clip(value: __il::Gc<crate::UnityEngine::AudioClip>);
            inst fn set_pitch(value: f32);
            inst fn set_time(value: f32);
        }
    }
}
