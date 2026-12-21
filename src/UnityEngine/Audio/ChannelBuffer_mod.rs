use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ChannelBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ChannelBuffer", feature = "UnityEngine+Audio+ChannelBuffer")]
    struct ChannelBuffer {
        fields {
            pub Buffer: crate::System::Span_1<f32>,
            pub m_ChannelCount: i32,
            pub m_FrameCount: i32,
        }
        methods {
            inst fn Clear();
            inst fn _ctor(buffer: crate::System::Span_1<f32>, channels: i32) = ".ctor";
            inst fn get_Item(channel: i32, frame: i32) -> f32;
            inst fn get_channelCount() -> i32;
            inst fn get_frameCount() -> i32;
            inst fn set_Item(channel: i32, frame: i32, value: f32);
        }
    }
}
