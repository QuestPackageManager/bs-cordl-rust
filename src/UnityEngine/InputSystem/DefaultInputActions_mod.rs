use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+DefaultInputActions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "DefaultInputActions", feature = "UnityEngine+InputSystem+DefaultInputActions")]
    class DefaultInputActions: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::UnityEngine::InputSystem::IInputActionCollection,
            crate::UnityEngine::InputSystem::IInputActionCollection2,
        }
        fields {
            pub _asset_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>,
            pub m_Player: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>,
            pub m_PlayerActionsCallbackInterface: __il::Gc<crate::UnityEngine::InputSystem::DefaultInputActions_IPlayerActions>,
            pub m_Player_Move: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_Player_Look: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_Player_Fire: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>,
            pub m_UIActionsCallbackInterface: __il::Gc<crate::UnityEngine::InputSystem::DefaultInputActions_IUIActions>,
            pub m_UI_Navigate: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI_Submit: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI_Cancel: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI_Point: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI_Click: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI_ScrollWheel: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI_MiddleClick: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI_RightClick: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI_TrackedDevicePosition: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_UI_TrackedDeviceOrientation: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_KeyboardMouseSchemeIndex: i32,
            pub m_GamepadSchemeIndex: i32,
            pub m_TouchSchemeIndex: i32,
            pub m_JoystickSchemeIndex: i32,
            pub m_XRSchemeIndex: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+DefaultInputActions+IPlayerActions")]
            IPlayerActions = crate::UnityEngine::InputSystem::DefaultInputActions_IPlayerActions;
            #[cfg(feature = "UnityEngine+InputSystem+DefaultInputActions+IUIActions")]
            IUIActions = crate::UnityEngine::InputSystem::DefaultInputActions_IUIActions;
            #[cfg(feature = "UnityEngine+InputSystem+DefaultInputActions+PlayerActions")]
            pub PlayerActions = crate::UnityEngine::InputSystem::DefaultInputActions_PlayerActions;
            #[cfg(feature = "UnityEngine+InputSystem+DefaultInputActions+UIActions")]
            pub UIActions = crate::UnityEngine::InputSystem::DefaultInputActions_UIActions;
        }
        methods {
            inst fn Contains(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> bool;
            inst fn Disable();
            inst fn Dispose();
            inst fn Enable();
            inst fn FindAction(actionNameOrId: __il::Gc<__il::Il2CppString>, throwIfNotFound: bool) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn FindBinding(bindingMask: crate::UnityEngine::InputSystem::InputBinding, action: __il::ByRefMut<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>) -> i32;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>>;
            ctor fn New();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn get_GamepadScheme() -> crate::UnityEngine::InputSystem::InputControlScheme;
            inst fn get_JoystickScheme() -> crate::UnityEngine::InputSystem::InputControlScheme;
            inst fn get_KeyboardMouseScheme() -> crate::UnityEngine::InputSystem::InputControlScheme;
            inst fn get_Player() -> crate::UnityEngine::InputSystem::DefaultInputActions_PlayerActions;
            inst fn get_TouchScheme() -> crate::UnityEngine::InputSystem::InputControlScheme;
            inst fn get_UI() -> crate::UnityEngine::InputSystem::DefaultInputActions_UIActions;
            inst fn get_XRScheme() -> crate::UnityEngine::InputSystem::InputControlScheme;
            inst fn get_asset() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>;
            inst fn get_bindingMask() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn get_bindings() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputBinding>>;
            inst fn get_controlSchemes() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::InputControlScheme>;
            inst fn get_devices() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>;
            inst fn set_bindingMask(value: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>);
            inst fn set_devices(value: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+DefaultInputActions+IPlayerActions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "DefaultInputActions/IPlayerActions", feature = "UnityEngine+InputSystem+DefaultInputActions+IPlayerActions")]
    interface DefaultInputActions_IPlayerActions, contract = DefaultInputActions_IPlayerActions_Methods {
        methods {
            virtual(2) fn OnFire(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(1) fn OnLook(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(0) fn OnMove(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+DefaultInputActions+IUIActions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "DefaultInputActions/IUIActions", feature = "UnityEngine+InputSystem+DefaultInputActions+IUIActions")]
    interface DefaultInputActions_IUIActions, contract = DefaultInputActions_IUIActions_Methods {
        methods {
            virtual(2) fn OnCancel(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(4) fn OnClick(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(6) fn OnMiddleClick(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(0) fn OnNavigate(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(3) fn OnPoint(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(7) fn OnRightClick(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(5) fn OnScrollWheel(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(1) fn OnSubmit(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(9) fn OnTrackedDeviceOrientation(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(8) fn OnTrackedDevicePosition(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+DefaultInputActions+PlayerActions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "DefaultInputActions/PlayerActions", feature = "UnityEngine+InputSystem+DefaultInputActions+PlayerActions")]
    struct DefaultInputActions_PlayerActions {
        fields {
            pub m_Wrapper: __il::Gc<crate::UnityEngine::InputSystem::DefaultInputActions>,
        }
        methods {
            inst fn Disable();
            inst fn Enable();
            inst fn Get() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>;
            inst fn SetCallbacks(instance: __il::Gc<crate::UnityEngine::InputSystem::DefaultInputActions_IPlayerActions>);
            inst fn _ctor(wrapper: __il::Gc<crate::UnityEngine::InputSystem::DefaultInputActions>) = ".ctor";
            inst fn get_Fire() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_Look() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_Move() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_enabled() -> bool;
            static fn op_Implicit(set: crate::UnityEngine::InputSystem::DefaultInputActions_PlayerActions) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+DefaultInputActions+UIActions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "DefaultInputActions/UIActions", feature = "UnityEngine+InputSystem+DefaultInputActions+UIActions")]
    struct DefaultInputActions_UIActions {
        fields {
            pub m_Wrapper: __il::Gc<crate::UnityEngine::InputSystem::DefaultInputActions>,
        }
        methods {
            inst fn Disable();
            inst fn Enable();
            inst fn Get() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>;
            inst fn SetCallbacks(instance: __il::Gc<crate::UnityEngine::InputSystem::DefaultInputActions_IUIActions>);
            inst fn _ctor(wrapper: __il::Gc<crate::UnityEngine::InputSystem::DefaultInputActions>) = ".ctor";
            inst fn get_Cancel() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_Click() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_MiddleClick() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_Navigate() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_Point() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_RightClick() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_ScrollWheel() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_Submit() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_TrackedDeviceOrientation() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_TrackedDevicePosition() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_enabled() -> bool;
            static fn op_Implicit(set: crate::UnityEngine::InputSystem::DefaultInputActions_UIActions) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>;
        }
    }
}
