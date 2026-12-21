use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityOpus+Library")]
cordl_type! {
    #[il2cpp("UnityOpus", "Library", feature = "UnityOpus+Library")]
    class Library: __il::Il2CppObject {
        consts {
            dllName: &'static str = "unityopus";
            maximumPacketDuration: i32 = 5760i32;
        }
        methods {
            ctor fn New();
            static fn OpusDecode(decoder: crate::System::IntPtr, data: __il::Gc<__il::Il2CppArray<u8>>, len: i32, pcm: __il::Gc<__il::Il2CppArray<i16>>, frameSize: i32, decodeFec: i32) -> i32;
            static fn OpusDecodeFloat(decoder: crate::System::IntPtr, data: __il::Gc<__il::Il2CppArray<u8>>, len: i32, pcm: __il::Gc<__il::Il2CppArray<f32>>, frameSize: i32, decodeFec: i32) -> i32;
            static fn OpusDecoderCreate(samplingFrequency: crate::UnityOpus::SamplingFrequency, channels: crate::UnityOpus::NumChannels, error: __il::ByRefMut<crate::UnityOpus::ErrorCode>) -> crate::System::IntPtr;
            static fn OpusDecoderDestroy(decoder: crate::System::IntPtr);
            static fn OpusEncode(encoder: crate::System::IntPtr, pcm: __il::Gc<__il::Il2CppArray<i16>>, frameSize: i32, data: __il::Gc<__il::Il2CppArray<u8>>, maxDataBytes: i32) -> i32;
            static fn OpusEncodeFloat(encoder: crate::System::IntPtr, pcm: __il::Gc<__il::Il2CppArray<f32>>, frameSize: i32, data: __il::Gc<__il::Il2CppArray<u8>>, maxDataBytes: i32) -> i32;
            static fn OpusEncoderCreate(samplingFrequency: crate::UnityOpus::SamplingFrequency, channels: crate::UnityOpus::NumChannels, application: crate::UnityOpus::OpusApplication, error: __il::ByRefMut<crate::UnityOpus::ErrorCode>) -> crate::System::IntPtr;
            static fn OpusEncoderDestroy(encoder: crate::System::IntPtr);
            static fn OpusEncoderSetBitrate(encoder: crate::System::IntPtr, bitrate: i32) -> i32;
            static fn OpusEncoderSetComplexity(encoder: crate::System::IntPtr, complexity: i32) -> i32;
            static fn OpusEncoderSetSignal(encoder: crate::System::IntPtr, signal: crate::UnityOpus::OpusSignal) -> i32;
            static fn OpusPcmSoftClip(pcm: __il::Gc<__il::Il2CppArray<f32>>, frameSize: i32, channels: crate::UnityOpus::NumChannels, softclipMem: __il::Gc<__il::Il2CppArray<f32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
