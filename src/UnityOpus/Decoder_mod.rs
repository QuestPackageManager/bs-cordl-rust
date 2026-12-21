use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityOpus+Decoder")]
cordl_type! {
    #[il2cpp("UnityOpus", "Decoder", feature = "UnityOpus+Decoder")]
    class Decoder: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub decoder: crate::System::IntPtr,
            pub channels: crate::UnityOpus::NumChannels,
            pub softclipMem: __il::Gc<__il::Il2CppArray<f32>>,
            pub disposedValue: bool,
        }
        consts {
            maximumPacketDuration: i32 = 5760i32;
        }
        methods {
            inst fn Decode(data: __il::Gc<__il::Il2CppArray<u8>>, dataLength: i32, pcm: __il::Gc<__il::Il2CppArray<f32>>, decodeFec: i32) -> i32;
            inst fn Dispose_1() = "Dispose";
            virtual(5) fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            ctor fn New(samplingFrequency: crate::UnityOpus::SamplingFrequency, channels: crate::UnityOpus::NumChannels);
            inst fn _ctor(samplingFrequency: crate::UnityOpus::SamplingFrequency, channels: crate::UnityOpus::NumChannels) = ".ctor";
        }
    }
}
