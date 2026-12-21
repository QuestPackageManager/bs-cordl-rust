use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+KeyControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "KeyControl", feature = "UnityEngine+InputSystem+Controls+KeyControl")]
    class KeyControl: crate::UnityEngine::InputSystem::Controls::ButtonControl {
        fields {
            pub _keyCode_k__BackingField: crate::UnityEngine::InputSystem::Key,
            pub m_ScanCode: i32,
        }
        methods {
            ctor fn New();
            virtual(14) fn RefreshConfiguration();
            inst fn _ctor() = ".ctor";
            inst fn get_keyCode() -> crate::UnityEngine::InputSystem::Key;
            inst fn get_scanCode() -> i32;
            inst fn set_keyCode(value: crate::UnityEngine::InputSystem::Key);
        }
    }
}
