use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+VoipSampleRate")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "VoipSampleRate")]
    enum VoipSampleRate: i32 {
        HZ24000 = 1i32,
        HZ44100 = 2i32,
        HZ48000 = 3i32,
        Unknown = 0i32,
    }
}
