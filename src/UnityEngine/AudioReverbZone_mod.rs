use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioReverbZone")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioReverbZone", feature = "UnityEngine+AudioReverbZone")]
    class AudioReverbZone: crate::UnityEngine::Behaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_HFReference() -> f32;
            static fn get_HFReference_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_LFReference() -> f32;
            static fn get_LFReference_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_decayHFRatio() -> f32;
            static fn get_decayHFRatio_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_decayTime() -> f32;
            static fn get_decayTime_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_density() -> f32;
            static fn get_density_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_diffusion() -> f32;
            static fn get_diffusion_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_maxDistance() -> f32;
            static fn get_maxDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_minDistance() -> f32;
            static fn get_minDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_reflections() -> i32;
            inst fn get_reflectionsDelay() -> f32;
            static fn get_reflectionsDelay_Injected(_unity_self: crate::System::IntPtr) -> f32;
            static fn get_reflections_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_reverb() -> i32;
            inst fn get_reverbDelay() -> f32;
            static fn get_reverbDelay_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_reverbPreset() -> crate::UnityEngine::AudioReverbPreset;
            static fn get_reverbPreset_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::AudioReverbPreset;
            static fn get_reverb_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_room() -> i32;
            inst fn get_roomHF() -> i32;
            static fn get_roomHF_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_roomLF() -> i32;
            static fn get_roomLF_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_roomRolloffFactor() -> f32;
            static fn get_room_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn set_HFReference(value: f32);
            static fn set_HFReference_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_LFReference(value: f32);
            static fn set_LFReference_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_decayHFRatio(value: f32);
            static fn set_decayHFRatio_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_decayTime(value: f32);
            static fn set_decayTime_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_density(value: f32);
            static fn set_density_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_diffusion(value: f32);
            static fn set_diffusion_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_maxDistance(value: f32);
            static fn set_maxDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_minDistance(value: f32);
            static fn set_minDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_reflections(value: i32);
            inst fn set_reflectionsDelay(value: f32);
            static fn set_reflectionsDelay_Injected(_unity_self: crate::System::IntPtr, value: f32);
            static fn set_reflections_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_reverb(value: i32);
            inst fn set_reverbDelay(value: f32);
            static fn set_reverbDelay_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_reverbPreset(value: crate::UnityEngine::AudioReverbPreset);
            static fn set_reverbPreset_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::AudioReverbPreset);
            static fn set_reverb_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_room(value: i32);
            inst fn set_roomHF(value: i32);
            static fn set_roomHF_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_roomLF(value: i32);
            static fn set_roomLF_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_roomRolloffFactor(value: f32);
            static fn set_room_Injected(_unity_self: crate::System::IntPtr, value: i32);
        }
    }
}
