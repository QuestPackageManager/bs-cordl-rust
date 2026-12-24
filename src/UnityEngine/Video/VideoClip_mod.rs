use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoClip")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoClip", feature = "UnityEngine+Video+VideoClip")]
    class VideoClip: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            inst fn GetAudioChannelCount(audioTrackIdx: u16) -> u16;
            static fn GetAudioChannelCount_Injected(_unity_self: crate::System::IntPtr, audioTrackIdx: u16) -> u16;
            inst fn GetAudioLanguage(audioTrackIdx: u16) -> __il::Gc<__il::Il2CppString>;
            static fn GetAudioLanguage_Injected(_unity_self: crate::System::IntPtr, audioTrackIdx: u16, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn GetAudioSampleRate(audioTrackIdx: u16) -> u32;
            static fn GetAudioSampleRate_Injected(_unity_self: crate::System::IntPtr, audioTrackIdx: u16) -> u32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_audioTrackCount() -> u16;
            static fn get_audioTrackCount_Injected(_unity_self: crate::System::IntPtr) -> u16;
            inst fn get_frameCount() -> u64;
            static fn get_frameCount_Injected(_unity_self: crate::System::IntPtr) -> u64;
            inst fn get_frameRate() -> f64;
            static fn get_frameRate_Injected(_unity_self: crate::System::IntPtr) -> f64;
            inst fn get_height() -> u32;
            static fn get_height_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn get_length() -> f64;
            static fn get_length_Injected(_unity_self: crate::System::IntPtr) -> f64;
            inst fn get_originalPath() -> __il::Gc<__il::Il2CppString>;
            static fn get_originalPath_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn get_pixelAspectRatioDenominator() -> u32;
            static fn get_pixelAspectRatioDenominator_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn get_pixelAspectRatioNumerator() -> u32;
            static fn get_pixelAspectRatioNumerator_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn get_sRGB() -> bool;
            static fn get_sRGB_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_width() -> u32;
            static fn get_width_Injected(_unity_self: crate::System::IntPtr) -> u32;
        }
    }
}
