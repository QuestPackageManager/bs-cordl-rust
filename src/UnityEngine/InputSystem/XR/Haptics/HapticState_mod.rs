use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+Haptics+HapticState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR.Haptics", "HapticState", feature = "UnityEngine+InputSystem+XR+Haptics+HapticState")]
    struct HapticState {
        fields {
            pub _samplesQueued_k__BackingField: u32,
            pub _samplesAvailable_k__BackingField: u32,
        }
        methods {
            inst fn _ctor(samplesQueued: u32, samplesAvailable: u32) = ".ctor";
            inst fn get_samplesAvailable() -> u32;
            inst fn get_samplesQueued() -> u32;
            inst fn set_samplesAvailable(value: u32);
            inst fn set_samplesQueued(value: u32);
        }
    }
}
