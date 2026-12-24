use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+IInputActionCollection")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "IInputActionCollection", feature = "UnityEngine+InputSystem+IInputActionCollection")]
    interface IInputActionCollection, contract = IInputActionCollection_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(5) fn Contains(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> bool;
            virtual(7) fn Disable();
            virtual(6) fn Enable();
            virtual(0) fn get_bindingMask() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>;
            virtual(4) fn get_controlSchemes() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::InputControlScheme>;
            virtual(2) fn get_devices() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>;
            virtual(1) fn set_bindingMask(value: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>);
            virtual(3) fn set_devices(value: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>);
        }
    }
}
