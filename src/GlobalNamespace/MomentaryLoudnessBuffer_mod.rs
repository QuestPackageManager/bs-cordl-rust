use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MomentaryLoudnessBuffer")]
cordl_type! {
    #[il2cpp("", "MomentaryLoudnessBuffer", feature = "MomentaryLoudnessBuffer")]
    class MomentaryLoudnessBuffer: __il::Il2CppObject {
        fields {
            pub nextDataIndex: i32,
            pub _buffer: __il::Gc<__il::Il2CppArray<f32>>,
            pub _readingInterval: i32,
        }
        methods {
            inst fn AddSample(data: f32);
            ctor fn New(numChannels: i32, sampleFrequency: i32, momentaryWindowDuration: f32, readingsPerBuffer: i32);
            inst fn _ctor(numChannels: i32, sampleFrequency: i32, momentaryWindowDuration: f32, readingsPerBuffer: i32) = ".ctor";
            inst fn get_buffer() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn get_isNextReadingIntervalReady() -> bool;
        }
    }
}
