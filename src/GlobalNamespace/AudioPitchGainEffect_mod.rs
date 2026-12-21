use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioPitchGainEffect")]
cordl_type! {
    #[il2cpp("", "AudioPitchGainEffect", feature = "AudioPitchGainEffect")]
    class AudioPitchGainEffect: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _duration: f32,
            pub _pitchCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _gainCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _currentCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub _startPitch: f32,
            pub _startVolume: f32,
        }
        methods {
            inst fn InterruptEffect();
            ctor fn New();
            inst fn SetAudioSource(audioSource: __il::Gc<crate::UnityEngine::AudioSource>);
            inst fn Start();
            inst fn StartEffect(volumeScale: f32, finishCallback: __il::Gc<crate::System::Action>);
            inst fn StartEffectCoroutine(volumeScale: f32, finishCallback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
