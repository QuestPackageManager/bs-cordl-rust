use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LufsMetering+SplitAudioJob")]
cordl_type! {
    #[il2cpp("LufsMetering", "SplitAudioJob", feature = "LufsMetering+SplitAudioJob")]
    struct SplitAudioJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub channelData: crate::Unity::Collections::NativeArray_1<f32>,
            pub interleavedData: crate::Unity::Collections::NativeArray_1<f32>,
            pub mumChannels: i32,
            pub channel: i32,
        }
        methods {
            static fn Create(interleavedData: crate::Unity::Collections::NativeArray_1<f32>, channelData: crate::Unity::Collections::NativeArray_1<f32>, numChannels: i32, channel: i32) -> crate::LufsMetering::SplitAudioJob;
            inst fn Execute(i: i32);
        }
    }
}
