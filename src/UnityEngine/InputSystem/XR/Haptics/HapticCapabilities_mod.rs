use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+Haptics+HapticCapabilities")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR.Haptics", "HapticCapabilities", feature = "UnityEngine+InputSystem+XR+Haptics+HapticCapabilities")]
    struct HapticCapabilities {
        fields {
            pub _numChannels_k__BackingField: u32,
            pub _supportsImpulse_k__BackingField: bool,
            pub _supportsBuffer_k__BackingField: bool,
            pub _frequencyHz_k__BackingField: u32,
            pub _maxBufferSize_k__BackingField: u32,
            pub _optimalBufferSize_k__BackingField: u32,
        }
        methods {
            inst fn _ctor__cordl_bool__cordl_bool_u32_u32_u32_0(numChannels: u32, supportsImpulse: bool, supportsBuffer: bool, frequencyHz: u32, maxBufferSize: u32, optimalBufferSize: u32) = ".ctor";
            inst fn _ctor_u32_u32_1(numChannels: u32, frequencyHz: u32, maxBufferSize: u32) = ".ctor";
            inst fn get_frequencyHz() -> u32;
            inst fn get_maxBufferSize() -> u32;
            inst fn get_numChannels() -> u32;
            inst fn get_optimalBufferSize() -> u32;
            inst fn get_supportsBuffer() -> bool;
            inst fn get_supportsImpulse() -> bool;
        }
    }
}
