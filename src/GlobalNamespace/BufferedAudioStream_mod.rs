use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BufferedAudioStream")]
cordl_type! {
    #[il2cpp("", "BufferedAudioStream", feature = "BufferedAudioStream")]
    class BufferedAudioStream: __il::Il2CppObject {
        fields {
            pub audio: __il::Gc<crate::UnityEngine::AudioSource>,
            pub audioBuffer: __il::Gc<__il::Il2CppArray<f32>>,
            pub writePos: i32,
            pub playbackDelayRemaining: f32,
            pub remainingBufferTime: f32,
        }
        consts {
            VerboseLogging: bool = false;
            bufferLengthSeconds: f32 = 0.25f32;
            bufferSize: i32 = 12000i32;
            playbackDelayTimeSeconds: f32 = 0.05f32;
            sampleRate: i32 = 48000i32;
        }
        methods {
            inst fn AddData(samples: __il::Gc<__il::Il2CppArray<f32>>);
            ctor fn New(audio: __il::Gc<crate::UnityEngine::AudioSource>);
            inst fn Stop();
            inst fn Update();
            inst fn _ctor(audio: __il::Gc<crate::UnityEngine::AudioSource>) = ".ctor";
        }
    }
}
