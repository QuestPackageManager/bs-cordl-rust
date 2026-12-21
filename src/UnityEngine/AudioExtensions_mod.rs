use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioExtensions", feature = "UnityEngine+AudioExtensions")]
    class AudioExtensions: __il::Il2CppObject {
        methods {
            static fn ChannelCount(speakerMode: crate::UnityEngine::AudioSpeakerMode) -> i32;
        }
    }
}
