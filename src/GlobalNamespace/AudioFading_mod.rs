use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioFading")]
cordl_type! {
    #[il2cpp("", "AudioFading", feature = "AudioFading")]
    class AudioFading: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _smooth: f32,
            pub _fadeInOnStart: bool,
            pub _targetVolume: f32,
        }
        methods {
            inst fn FadeIn();
            inst fn FadeOut();
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
