use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioClipQueue")]
cordl_type! {
    #[il2cpp("", "AudioClipQueue", feature = "AudioClipQueue")]
    class AudioClipQueue: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _queue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::AudioClipQueue_AudioClipWithDelay>>>,
        }
        types {
            #[cfg(feature = "AudioClipQueue+AudioClipWithDelay")]
            pub AudioClipWithDelay = crate::GlobalNamespace::AudioClipQueue_AudioClipWithDelay;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn PlayAudioClipWithDelay(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, delay: f32);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AudioClipQueue+AudioClipWithDelay")]
cordl_type! {
    #[il2cpp("", "AudioClipQueue/AudioClipWithDelay", feature = "AudioClipQueue+AudioClipWithDelay")]
    class AudioClipQueue_AudioClipWithDelay: __il::Il2CppObject {
        fields {
            pub audioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub delay: f32,
        }
        methods {
            ctor fn New(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, delay: f32);
            inst fn _ctor(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, delay: f32) = ".ctor";
        }
    }
}
