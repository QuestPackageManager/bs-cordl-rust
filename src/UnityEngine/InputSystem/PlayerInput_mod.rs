use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerInput")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerInput", feature = "UnityEngine+InputSystem+PlayerInput")]
    class PlayerInput: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_AllMapsHashCode: i32,
            pub m_Actions: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>,
            pub m_NotificationBehavior: crate::UnityEngine::InputSystem::PlayerNotifications,
            pub m_UIInputModule: __il::Gc<crate::UnityEngine::InputSystem::UI::InputSystemUIInputModule>,
            pub m_DeviceLostEvent: __il::Gc<crate::UnityEngine::InputSystem::PlayerInput_DeviceLostEvent>,
            pub m_DeviceRegainedEvent: __il::Gc<crate::UnityEngine::InputSystem::PlayerInput_DeviceRegainedEvent>,
            pub m_ControlsChangedEvent: __il::Gc<crate::UnityEngine::InputSystem::PlayerInput_ControlsChangedEvent>,
            pub m_ActionEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput_ActionEvent>>>,
            pub m_NeverAutoSwitchControlSchemes: bool,
            pub m_DefaultControlScheme: __il::Gc<__il::Il2CppString>,
            pub m_DefaultActionMap: __il::Gc<__il::Il2CppString>,
            pub m_SplitScreenIndex: i32,
            pub m_Camera: __il::Gc<crate::UnityEngine::Camera>,
            pub m_InputValueObject: __il::Gc<crate::UnityEngine::InputSystem::InputValue>,
            pub m_CurrentActionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>,
            pub m_PlayerIndex: i32,
            pub m_InputActive: bool,
            pub m_Enabled: bool,
            pub m_ActionsInitialized: bool,
            pub m_ActionMessageNames: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub m_InputUser: crate::UnityEngine::InputSystem::Users::InputUser,
            pub m_ActionTriggeredDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_DeviceLostCallbacks: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>>,
            pub m_DeviceRegainedCallbacks: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>>,
            pub m_ControlsChangedCallbacks: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>>,
            pub m_ActionTriggeredCallbacks: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>>,
            pub m_UnpairedDeviceUsedDelegate: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>,
            pub m_PreFilterUnpairedDeviceUsedDelegate: __il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, bool>>,
            pub m_OnUnpairedDeviceUsedHooked: bool,
            pub m_DeviceChangeDelegate: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::InputDeviceChange>>,
            pub m_OnDeviceChangeHooked: bool,
        }
        consts {
            ControlsChangedMessage: &'static str = "OnControlsChanged";
            DeviceLostMessage: &'static str = "OnDeviceLost";
            DeviceRegainedMessage: &'static str = "OnDeviceRegained";
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+PlayerInput+ActionEvent")]
            pub ActionEvent = crate::UnityEngine::InputSystem::PlayerInput_ActionEvent;
            #[cfg(feature = "UnityEngine+InputSystem+PlayerInput+ControlsChangedEvent")]
            pub ControlsChangedEvent = crate::UnityEngine::InputSystem::PlayerInput_ControlsChangedEvent;
            #[cfg(feature = "UnityEngine+InputSystem+PlayerInput+DeviceLostEvent")]
            pub DeviceLostEvent = crate::UnityEngine::InputSystem::PlayerInput_DeviceLostEvent;
            #[cfg(feature = "UnityEngine+InputSystem+PlayerInput+DeviceRegainedEvent")]
            pub DeviceRegainedEvent = crate::UnityEngine::InputSystem::PlayerInput_DeviceRegainedEvent;
        }
        methods {
            inst fn ActivateInput();
            inst fn AssignPlayerIndex();
            inst fn AssignUserAndDevices();
            inst fn CacheMessageNames();
            inst fn ClearCaches();
            inst fn CopyActionAssetAndApplyBindingOverrides();
            inst fn DeactivateInput();
            inst fn DebugLogAction(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            static fn DoInstantiate(prefab: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput>;
            static fn FindFirstPairedToDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput>;
            inst fn GetDevice<TDevice>() -> TDevice;
            static fn GetPlayerByIndex(playerIndex: i32) -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput>;
            inst fn HandleControlsChanged();
            inst fn HandleDeviceLost();
            inst fn HandleDeviceRegained();
            inst fn HaveBindingForDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            inst fn InitializeActions();
            inst fn InstallOnActionTriggeredHook();
            static fn Instantiate_Il2CppArray1(prefab: __il::Gc<crate::UnityEngine::GameObject>, playerIndex: i32, controlScheme: __il::Gc<__il::Il2CppString>, splitScreenIndex: i32, pairWithDevices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>) -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput> = "Instantiate";
            static fn Instantiate_InputDevice0(prefab: __il::Gc<crate::UnityEngine::GameObject>, playerIndex: i32, controlScheme: __il::Gc<__il::Il2CppString>, splitScreenIndex: i32, pairWithDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput> = "Instantiate";
            ctor fn New();
            inst fn OnActionTriggered(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnDeviceChange(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, change: crate::UnityEngine::InputSystem::InputDeviceChange);
            inst fn OnDisable();
            inst fn OnEnable();
            static fn OnPreFilterUnpairedDeviceUsed(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
            inst fn OnUnpairedDeviceUsed(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            static fn OnUserChange(user: crate::UnityEngine::InputSystem::Users::InputUser, change: crate::UnityEngine::InputSystem::Users::InputUserChange, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn PassivateInput();
            inst fn StartListeningForDeviceChanges();
            inst fn StartListeningForUnpairedDeviceActivity();
            inst fn StopListeningForDeviceChanges();
            inst fn StopListeningForUnpairedDeviceActivity();
            inst fn SwitchControlSchemeInternal(controlScheme: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlScheme>, devices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>);
            inst fn SwitchCurrentActionMap(mapNameOrId: __il::Gc<__il::Il2CppString>);
            inst fn SwitchCurrentControlScheme_Il2CppArray0(devices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>) -> bool = "SwitchCurrentControlScheme";
            inst fn SwitchCurrentControlScheme_Il2CppString_Il2CppArray1(controlScheme: __il::Gc<__il::Il2CppString>, devices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>) = "SwitchCurrentControlScheme";
            inst fn TryToActivateControlScheme(controlScheme: crate::UnityEngine::InputSystem::InputControlScheme) -> bool;
            inst fn UnassignUserAndDevices();
            inst fn UninitializeActions();
            inst fn UninstallOnActionTriggeredHook();
            inst fn UpdateDelegates();
            inst fn _ctor() = ".ctor";
            inst fn add_onActionTriggered(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn add_onControlsChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            inst fn add_onDeviceLost(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            inst fn add_onDeviceRegained(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            inst fn get_actionEvents() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput_ActionEvent>>;
            inst fn get_actions() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>;
            inst fn get_active() -> bool;
            static fn get_all() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>;
            inst fn get_camera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_controlsChangedEvent() -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput_ControlsChangedEvent>;
            inst fn get_currentActionMap() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>;
            inst fn get_currentControlScheme() -> __il::Gc<__il::Il2CppString>;
            inst fn get_defaultActionMap() -> __il::Gc<__il::Il2CppString>;
            inst fn get_defaultControlScheme() -> __il::Gc<__il::Il2CppString>;
            inst fn get_deviceLostEvent() -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput_DeviceLostEvent>;
            inst fn get_deviceRegainedEvent() -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput_DeviceRegainedEvent>;
            inst fn get_devices() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>;
            inst fn get_hasMissingRequiredDevices() -> bool;
            inst fn get_inputIsActive() -> bool;
            static fn get_isSinglePlayer() -> bool;
            inst fn get_neverAutoSwitchControlSchemes() -> bool;
            inst fn get_notificationBehavior() -> crate::UnityEngine::InputSystem::PlayerNotifications;
            inst fn get_playerIndex() -> i32;
            inst fn get_splitScreenIndex() -> i32;
            inst fn get_uiInputModule() -> __il::Gc<crate::UnityEngine::InputSystem::UI::InputSystemUIInputModule>;
            inst fn get_user() -> crate::UnityEngine::InputSystem::Users::InputUser;
            inst fn remove_onActionTriggered(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn remove_onControlsChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            inst fn remove_onDeviceLost(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            inst fn remove_onDeviceRegained(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            inst fn set_actionEvents(value: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput_ActionEvent>>);
            inst fn set_actions(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>);
            inst fn set_camera(value: __il::Gc<crate::UnityEngine::Camera>);
            inst fn set_currentActionMap(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>);
            inst fn set_defaultActionMap(value: __il::Gc<__il::Il2CppString>);
            inst fn set_defaultControlScheme(value: __il::Gc<__il::Il2CppString>);
            inst fn set_neverAutoSwitchControlSchemes(value: bool);
            inst fn set_notificationBehavior(value: crate::UnityEngine::InputSystem::PlayerNotifications);
            inst fn set_uiInputModule(value: __il::Gc<crate::UnityEngine::InputSystem::UI::InputSystemUIInputModule>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerInput+ActionEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerInput/ActionEvent", feature = "UnityEngine+InputSystem+PlayerInput+ActionEvent")]
    class PlayerInput_ActionEvent: crate::UnityEngine::Events::UnityEvent_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext> {
        fields {
            pub m_ActionId: __il::Gc<__il::Il2CppString>,
            pub m_ActionName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Guid_Il2CppString2(actionGUID: crate::System::Guid, name: __il::Gc<__il::Il2CppString>);
            ctor fn New_InputAction1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Guid_Il2CppString2(actionGUID: crate::System::Guid, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_InputAction1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) = ".ctor";
            inst fn get_actionId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_actionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerInput+ControlsChangedEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerInput/ControlsChangedEvent", feature = "UnityEngine+InputSystem+PlayerInput+ControlsChangedEvent")]
    class PlayerInput_ControlsChangedEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerInput+DeviceLostEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerInput/DeviceLostEvent", feature = "UnityEngine+InputSystem+PlayerInput+DeviceLostEvent")]
    class PlayerInput_DeviceLostEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerInput+DeviceRegainedEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerInput/DeviceRegainedEvent", feature = "UnityEngine+InputSystem+PlayerInput+DeviceRegainedEvent")]
    class PlayerInput_DeviceRegainedEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
