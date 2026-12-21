use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidGyroscope")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidGyroscope", feature = "UnityEngine+InputSystem+Android+AndroidGyroscope")]
    class AndroidGyroscope: crate::UnityEngine::InputSystem::Gyroscope {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
