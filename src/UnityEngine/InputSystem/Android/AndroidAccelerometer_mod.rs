use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidAccelerometer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidAccelerometer", feature = "UnityEngine+InputSystem+Android+AndroidAccelerometer")]
    class AndroidAccelerometer: crate::UnityEngine::InputSystem::Accelerometer {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
