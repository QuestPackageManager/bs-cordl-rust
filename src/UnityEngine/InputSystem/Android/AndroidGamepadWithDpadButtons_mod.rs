use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidGamepadWithDpadButtons")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidGamepadWithDpadButtons", feature = "UnityEngine+InputSystem+Android+AndroidGamepadWithDpadButtons")]
    class AndroidGamepadWithDpadButtons: crate::UnityEngine::InputSystem::Android::AndroidGamepad {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
