use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidPressureSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidPressureSensor", feature = "UnityEngine+InputSystem+Android+AndroidPressureSensor")]
    class AndroidPressureSensor: crate::UnityEngine::InputSystem::PressureSensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
