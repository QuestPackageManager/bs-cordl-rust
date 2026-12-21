use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+XboxOneGamepadAndroid")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "XboxOneGamepadAndroid", feature = "UnityEngine+InputSystem+Android+XboxOneGamepadAndroid")]
    class XboxOneGamepadAndroid: crate::UnityEngine::InputSystem::XInput::XInputController {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
