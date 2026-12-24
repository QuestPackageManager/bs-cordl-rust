use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AdaptiveSfxVolume")]
cordl_type! {
    #[il2cpp("", "AdaptiveSfxVolume", feature = "AdaptiveSfxVolume")]
    class AdaptiveSfxVolume: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
            pub _initData: __il::Gc<crate::GlobalNamespace::AdaptiveSfxVolume_InitData>,
            pub _minThreshold: f32,
            pub _buffer: __il::Gc<crate::GlobalNamespace::MomentaryLoudnessBuffer>,
            pub _lufsMeter: __il::Gc<crate::LufsMetering::LufsMeter>,
            pub _loudnessHistory: __il::Gc<crate::GlobalNamespace::MomentaryLoudnessHistory>,
        }
        consts {
            kAverageLoudnessFrames: i32 = 12i32;
            kReadingsPerBuffer: i32 = 4i32;
        }
        types {
            #[cfg(feature = "AdaptiveSfxVolume+InitData")]
            pub InitData = crate::GlobalNamespace::AdaptiveSfxVolume_InitData;
        }
        methods {
            inst fn ApplyLoudness(songLoudness: f32);
            ctor fn New();
            inst fn OnAudioFilterRead(data: __il::Gc<__il::Il2CppArray<f32>>, channels: i32);
            inst fn OnDisable();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AdaptiveSfxVolume+InitData")]
cordl_type! {
    #[il2cpp("", "AdaptiveSfxVolume/InitData", feature = "AdaptiveSfxVolume+InitData")]
    class AdaptiveSfxVolume_InitData: __il::Il2CppObject {
        fields {
            pub userSettingsVolumeOffset: f32,
            pub adaptiveSfx: bool,
            pub frequency: i32,
        }
        methods {
            ctor fn New(userSettingsVolumeOffset: f32, adaptiveSfx: bool, frequency: i32);
            inst fn _ctor(userSettingsVolumeOffset: f32, adaptiveSfx: bool, frequency: i32) = ".ctor";
        }
    }
}
