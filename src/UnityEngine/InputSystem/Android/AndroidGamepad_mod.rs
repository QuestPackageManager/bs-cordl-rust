use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidGamepad")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidGamepad", feature = "UnityEngine+InputSystem+Android+AndroidGamepad")]
    class AndroidGamepad: crate::UnityEngine::InputSystem::Gamepad {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
