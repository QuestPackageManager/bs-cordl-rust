use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LufsMetering+LufsMeter")]
cordl_type! {
    #[il2cpp("LufsMetering", "LufsMeter", feature = "LufsMetering+LufsMeter")]
    class LufsMeter: __il::Il2CppObject {
        fields {
            pub _inputDataNative: __il::Gc<__il::Il2CppArray<crate::Unity::Collections::NativeArray_1<f32>>>,
            pub _outputDataNative: __il::Gc<__il::Il2CppArray<crate::Unity::Collections::NativeArray_1<f32>>>,
        }
        consts {
            kBlockSize: f32 = 0.4f32;
        }
        methods {
            inst fn AnalyzeClipLoudness(clip: __il::Gc<crate::UnityEngine::AudioClip>) -> crate::LufsMetering::LoudnessData;
            inst fn IntegratedLoudness(interleavedData: __il::Gc<__il::Il2CppArray<f32>>, numChannels: i32, rate: i32) -> crate::LufsMetering::LoudnessData;
            inst fn MomentaryLoudness(interleavedData: __il::Gc<__il::Il2CppArray<f32>>, numChannels: i32, rate: i32) -> f32;
            ctor fn New();
            inst fn SwapData();
            inst fn _ctor() = ".ctor";
        }
    }
}
