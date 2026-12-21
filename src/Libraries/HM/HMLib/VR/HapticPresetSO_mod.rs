use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Libraries+HM+HMLib+VR+HapticPresetSO")]
cordl_type! {
    #[il2cpp("Libraries.HM.HMLib.VR", "HapticPresetSO", feature = "Libraries+HM+HMLib+VR+HapticPresetSO")]
    class HapticPresetSO: crate::UnityEngine::ScriptableObject {
        fields {
            pub _duration: f32,
            pub _strength: f32,
            pub _frequency: f32,
            pub _continuous: bool,
            pub _useAdvancedHapticsOnSupportedPlatforms: bool,
            pub _ps5HapticsClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _hasPS5HapticsClip: crate::System::Nullable_1<bool>,
            pub _oculusHapticsClip: __il::Gc<crate::Oculus::Haptics::HapticClip>,
            pub _priority: u32,
            pub _overrideForTouchController: bool,
            pub _touchControllerOverrideHapticsClip: __il::Gc<crate::Oculus::Haptics::HapticClip>,
            pub _hasOculusHapticsClip: crate::System::Nullable_1<bool>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_hasOculusHapticsClip() -> bool;
            inst fn get_hasPS5HapticsClip() -> bool;
        }
    }
}
