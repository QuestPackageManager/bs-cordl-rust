use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidLightSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidLightSensor", feature = "UnityEngine+InputSystem+Android+AndroidLightSensor")]
    class AndroidLightSensor: crate::UnityEngine::InputSystem::LightSensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
