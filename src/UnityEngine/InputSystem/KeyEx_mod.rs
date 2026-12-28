use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+KeyEx")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "KeyEx", feature = "UnityEngine+InputSystem+KeyEx")]
    class KeyEx: __il::Il2CppObject {
        consts {
            IMESelected: crate::UnityEngine::InputSystem::Key = <crate::UnityEngine::InputSystem::Key>::IMESelected;
            RemappedIMESelected: i32 = 127i32;
        }
    }
}
