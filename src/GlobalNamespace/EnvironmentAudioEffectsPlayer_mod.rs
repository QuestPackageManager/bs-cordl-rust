use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentAudioEffectsPlayer")]
cordl_type! {
    #[il2cpp("", "EnvironmentAudioEffectsPlayer", feature = "EnvironmentAudioEffectsPlayer")]
    class EnvironmentAudioEffectsPlayer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
        }
        methods {
            ctor fn New();
            inst fn PlayEffect(clip: __il::Gc<crate::UnityEngine::AudioClip>, volume: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_audioSource() -> __il::Gc<crate::UnityEngine::AudioSource>;
        }
    }
}
