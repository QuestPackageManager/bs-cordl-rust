use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioConfiguration")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioConfiguration", feature = "UnityEngine+AudioConfiguration")]
    struct AudioConfiguration {
        fields {
            pub speakerMode: crate::UnityEngine::AudioSpeakerMode,
            pub dspBufferSize: i32,
            pub sampleRate: i32,
            pub numRealVoices: i32,
            pub numVirtualVoices: i32,
        }
    }
}
