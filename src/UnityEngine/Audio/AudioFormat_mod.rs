use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioFormat")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioFormat", feature = "UnityEngine+Audio+AudioFormat")]
    struct AudioFormat {
        fields {
            pub m_Config: crate::UnityEngine::AudioConfiguration,
        }
        methods {
            inst fn _ctor_AudioConfiguration0(config: crate::UnityEngine::AudioConfiguration) = ".ctor";
            inst fn _ctor_AudioSpeakerMode_i32_i32_1(speakerMode: crate::UnityEngine::AudioSpeakerMode, sampleRate: i32, bufferSize: i32) = ".ctor";
            inst fn get_audioConfiguration() -> crate::UnityEngine::AudioConfiguration;
            inst fn get_bufferFrameCount() -> i32;
            inst fn get_channelCount() -> i32;
            inst fn get_sampleRate() -> i32;
            inst fn get_speakerMode() -> crate::UnityEngine::AudioSpeakerMode;
        }
    }
}
