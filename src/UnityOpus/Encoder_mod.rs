use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityOpus+Encoder")]
cordl_type! {
    #[il2cpp("UnityOpus", "Encoder", feature = "UnityOpus+Encoder")]
    class Encoder: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub bitrate: i32,
            pub complexity: i32,
            pub signal: crate::UnityOpus::OpusSignal,
            pub encoder: crate::System::IntPtr,
            pub channels: crate::UnityOpus::NumChannels,
            pub disposedValue: bool,
        }
        methods {
            inst fn Dispose_1() = "Dispose";
            virtual(5) fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            inst fn Encode(pcm: __il::Gc<__il::Il2CppArray<f32>>, count: i32, output: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            virtual(1) fn Finalize();
            ctor fn New(samplingFrequency: crate::UnityOpus::SamplingFrequency, channels: crate::UnityOpus::NumChannels, application: crate::UnityOpus::OpusApplication);
            inst fn _ctor(samplingFrequency: crate::UnityOpus::SamplingFrequency, channels: crate::UnityOpus::NumChannels, application: crate::UnityOpus::OpusApplication) = ".ctor";
            inst fn get_Bitrate() -> i32;
            inst fn get_Complexity() -> i32;
            inst fn get_Signal() -> crate::UnityOpus::OpusSignal;
            inst fn set_Bitrate(value: i32);
            inst fn set_Complexity(value: i32);
            inst fn set_Signal(value: crate::UnityOpus::OpusSignal);
        }
    }
}
