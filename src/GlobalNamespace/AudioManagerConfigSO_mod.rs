use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioManagerConfigSO")]
cordl_type! {
    #[il2cpp("", "AudioManagerConfigSO", feature = "AudioManagerConfigSO")]
    class AudioManagerConfigSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _audioMixer: __il::Gc<crate::UnityEngine::Audio::AudioMixer>,
            pub _spatializerPluginLatency: f32,
            pub _spatializerSfxVolumeOffset: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_audioMixer() -> __il::Gc<crate::UnityEngine::Audio::AudioMixer>;
            inst fn get_spatializerPluginLatency() -> f32;
            inst fn get_spatializerSfxVolumeOffset() -> f32;
        }
    }
}
