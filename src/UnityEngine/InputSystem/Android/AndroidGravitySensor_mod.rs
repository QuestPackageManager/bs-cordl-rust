use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidGravitySensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidGravitySensor", feature = "UnityEngine+InputSystem+Android+AndroidGravitySensor")]
    class AndroidGravitySensor: crate::UnityEngine::InputSystem::GravitySensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
