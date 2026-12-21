use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputExtensions", feature = "UnityEngine+InputSystem+InputExtensions")]
    class InputExtensions: __il::Il2CppObject {
        methods {
            static fn IsActive(phase: crate::UnityEngine::InputSystem::TouchPhase) -> bool;
            static fn IsEndedOrCanceled(phase: crate::UnityEngine::InputSystem::TouchPhase) -> bool;
            static fn IsInProgress(phase: crate::UnityEngine::InputSystem::InputActionPhase) -> bool;
            static fn IsModifierKey(key: crate::UnityEngine::InputSystem::Key) -> bool;
            static fn IsTextInputKey(key: crate::UnityEngine::InputSystem::Key) -> bool;
        }
    }
}
