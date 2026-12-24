use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionReference")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionReference", feature = "UnityEngine+InputSystem+InputActionReference")]
    class InputActionReference: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_Asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>,
            pub m_ActionId: __il::Gc<__il::Il2CppString>,
            pub m_Action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
        }
        methods {
            inst fn CheckImmutableReference();
            static fn Create(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            static fn GetDisplayName(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> __il::Gc<__il::Il2CppString>;
            inst fn Invalidate();
            static fn InvalidateAll();
            ctor fn New();
            inst fn SetInternal(assetArg: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, actionArg: __il::Gc<crate::UnityEngine::InputSystem::InputAction>);
            inst fn Set_InputAction0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) = "Set";
            inst fn Set_InputActionAsset_Il2CppString_Il2CppString1(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, mapName: __il::Gc<__il::Il2CppString>, actionName: __il::Gc<__il::Il2CppString>) = "Set";
            inst fn ToDisplayName() -> __il::Gc<__il::Il2CppString>;
            inst fn ToInputAction() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_action() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_asset() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>;
            static fn op_Implicit(reference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
        }
    }
}
