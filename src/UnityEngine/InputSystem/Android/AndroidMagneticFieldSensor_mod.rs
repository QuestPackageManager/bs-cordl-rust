use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidMagneticFieldSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidMagneticFieldSensor", feature = "UnityEngine+InputSystem+Android+AndroidMagneticFieldSensor")]
    class AndroidMagneticFieldSensor: crate::UnityEngine::InputSystem::MagneticFieldSensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
