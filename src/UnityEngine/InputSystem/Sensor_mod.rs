use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Sensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "Sensor", feature = "UnityEngine+InputSystem+Sensor")]
    class Sensor: crate::UnityEngine::InputSystem::InputDevice {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_samplingFrequency() -> f32;
            inst fn set_samplingFrequency(value: f32);
        }
    }
}
