use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidGamepadWithDpadAxes")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidGamepadWithDpadAxes", feature = "UnityEngine+InputSystem+Android+AndroidGamepadWithDpadAxes")]
    class AndroidGamepadWithDpadAxes: crate::UnityEngine::InputSystem::Android::AndroidGamepad {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
