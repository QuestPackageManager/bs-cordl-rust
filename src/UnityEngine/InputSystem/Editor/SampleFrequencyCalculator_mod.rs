use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Editor+SampleFrequencyCalculator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Editor", "SampleFrequencyCalculator", feature = "UnityEngine+InputSystem+Editor+SampleFrequencyCalculator")]
    struct SampleFrequencyCalculator {
        fields {
            pub m_LastUpdateTime: f64,
            pub m_SampleCount: i32,
            pub _targetFrequency_k__BackingField: f32,
            pub _frequency_k__BackingField: f32,
        }
        methods {
            inst fn ProcessSample(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn Update_0() -> bool = "Update";
            inst fn Update_f64_1(realtimeSinceStartup: f64) -> bool = "Update";
            inst fn _ctor(targetFrequency: f32, realtimeSinceStartup: f64) = ".ctor";
            inst fn get_frequency() -> f32;
            inst fn get_targetFrequency() -> f32;
            inst fn set_frequency(value: f32);
            inst fn set_targetFrequency(value: f32);
        }
    }
}
