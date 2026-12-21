use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionProperty", feature = "UnityEngine+InputSystem+InputActionProperty")]
    struct InputActionProperty {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>,
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionReference>>,
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::InputActionProperty>,
        }
        fields {
            pub m_UseReference: bool,
            pub m_Action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_Reference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject3(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputAction1(other: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> bool = "Equals";
            inst fn Equals_InputActionProperty0(other: crate::UnityEngine::InputSystem::InputActionProperty) -> bool = "Equals";
            inst fn Equals_InputActionReference2(other: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_InputAction0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) = ".ctor";
            inst fn _ctor_InputActionReference1(reference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>) = ".ctor";
            inst fn get_action() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_reference() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_serializedAction() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_serializedReference() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::InputActionProperty, right: crate::UnityEngine::InputSystem::InputActionProperty) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::InputActionProperty, right: crate::UnityEngine::InputSystem::InputActionProperty) -> bool;
        }
    }
}
