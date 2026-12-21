use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidLinearAccelerationSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidLinearAccelerationSensor", feature = "UnityEngine+InputSystem+Android+AndroidLinearAccelerationSensor")]
    class AndroidLinearAccelerationSensor: crate::UnityEngine::InputSystem::LinearAccelerationSensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
