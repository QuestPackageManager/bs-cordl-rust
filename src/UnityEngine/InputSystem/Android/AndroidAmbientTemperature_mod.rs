use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidAmbientTemperature")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidAmbientTemperature", feature = "UnityEngine+InputSystem+Android+AndroidAmbientTemperature")]
    class AndroidAmbientTemperature: crate::UnityEngine::InputSystem::AmbientTemperatureSensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
