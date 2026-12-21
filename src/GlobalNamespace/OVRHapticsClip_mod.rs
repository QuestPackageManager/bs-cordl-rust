use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRHapticsClip")]
cordl_type! {
    #[il2cpp("", "OVRHapticsClip", feature = "OVRHapticsClip")]
    class OVRHapticsClip: __il::Il2CppObject {
        fields {
            pub _Count_k__BackingField: i32,
            pub _Capacity_k__BackingField: i32,
            pub _Samples_k__BackingField: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn InitializeFromAudioFloatTrack(sourceData: __il::Gc<__il::Il2CppArray<f32>>, sourceFrequency: f64, sourceChannelCount: i32, sourceChannel: i32);
            ctor fn New_0();
            ctor fn New_AudioClip_i32_4(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, channel: i32);
            ctor fn New_Il2CppArray_i32_2(samples: __il::Gc<__il::Il2CppArray<u8>>, samplesCount: i32);
            ctor fn New_OVRHapticsClip_OVRHapticsClip3(a: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>, b: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            ctor fn New_i32_1(capacity: i32);
            inst fn Reset();
            inst fn WriteSample(sample: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AudioClip_i32_4(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, channel: i32) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_2(samples: __il::Gc<__il::Il2CppArray<u8>>, samplesCount: i32) = ".ctor";
            inst fn _ctor_OVRHapticsClip_OVRHapticsClip3(a: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>, b: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_Samples() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn set_Capacity(value: i32);
            inst fn set_Count(value: i32);
            inst fn set_Samples(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
