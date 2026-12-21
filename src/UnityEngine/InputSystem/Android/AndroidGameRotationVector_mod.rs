use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidGameRotationVector")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidGameRotationVector", feature = "UnityEngine+InputSystem+Android+AndroidGameRotationVector")]
    class AndroidGameRotationVector: crate::UnityEngine::InputSystem::AttitudeSensor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
