use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidRotationVector")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidRotationVector", feature = "UnityEngine+InputSystem+Android+AndroidRotationVector")]
    class AndroidRotationVector: crate::UnityEngine::InputSystem::AttitudeSensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
