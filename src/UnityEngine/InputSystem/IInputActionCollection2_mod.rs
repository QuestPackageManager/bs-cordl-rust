use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+IInputActionCollection2")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "IInputActionCollection2", feature = "UnityEngine+InputSystem+IInputActionCollection2")]
    interface IInputActionCollection2, contract = IInputActionCollection2_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>,
            crate::System::Collections::IEnumerable,
            crate::UnityEngine::InputSystem::IInputActionCollection,
        }
        methods {
            virtual(1) fn FindAction(actionNameOrId: __il::Gc<__il::Il2CppString>, throwIfNotFound: bool) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            virtual(2) fn FindBinding(mask: crate::UnityEngine::InputSystem::InputBinding, action: __il::ByRefMut<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>) -> i32;
            virtual(0) fn get_bindings() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputBinding>>;
        }
    }
}
