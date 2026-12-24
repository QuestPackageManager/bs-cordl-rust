use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerInputManager")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerInputManager", feature = "UnityEngine+InputSystem+PlayerInputManager")]
    class PlayerInputManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_NotificationBehavior: crate::UnityEngine::InputSystem::PlayerNotifications,
            pub m_MaxPlayerCount: i32,
            pub m_AllowJoining: bool,
            pub m_JoinBehavior: crate::UnityEngine::InputSystem::PlayerJoinBehavior,
            pub m_PlayerJoinedEvent: __il::Gc<crate::UnityEngine::InputSystem::PlayerInputManager_PlayerJoinedEvent>,
            pub m_PlayerLeftEvent: __il::Gc<crate::UnityEngine::InputSystem::PlayerInputManager_PlayerLeftEvent>,
            pub m_JoinAction: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_PlayerPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_SplitScreen: bool,
            pub m_MaintainAspectRatioInSplitScreen: bool,
            pub m_FixedNumberOfSplitScreens: i32,
            pub m_SplitScreenRect: crate::UnityEngine::Rect,
            pub m_JoinActionDelegateHooked: bool,
            pub m_UnpairedDeviceUsedDelegateHooked: bool,
            pub m_JoinActionDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_UnpairedDeviceUsedDelegate: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>,
            pub m_PlayerJoinedCallbacks: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>>,
            pub m_PlayerLeftCallbacks: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>>,
        }
        consts {
            PlayerJoinedMessage: &'static str = "OnPlayerJoined";
            PlayerLeftMessage: &'static str = "OnPlayerLeft";
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+PlayerInputManager+PlayerJoinedEvent")]
            pub PlayerJoinedEvent = crate::UnityEngine::InputSystem::PlayerInputManager_PlayerJoinedEvent;
            #[cfg(feature = "UnityEngine+InputSystem+PlayerInputManager+PlayerLeftEvent")]
            pub PlayerLeftEvent = crate::UnityEngine::InputSystem::PlayerInputManager_PlayerLeftEvent;
        }
        methods {
            inst fn CheckIfPlayerCanJoin(playerIndex: i32) -> bool;
            inst fn DisableJoining();
            inst fn EnableJoining();
            inst fn IsDeviceUsableWithPlayerActions(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            inst fn JoinPlayerFromAction(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn JoinPlayerFromActionIfNotAlreadyJoined(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn JoinPlayerFromUI();
            inst fn JoinPlayer_Il2CppArray1(playerIndex: i32, splitScreenIndex: i32, controlScheme: __il::Gc<__il::Il2CppString>, pairWithDevices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>) -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput> = "JoinPlayer";
            inst fn JoinPlayer_InputDevice0(playerIndex: i32, splitScreenIndex: i32, controlScheme: __il::Gc<__il::Il2CppString>, pairWithDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInput> = "JoinPlayer";
            ctor fn New();
            inst fn NotifyPlayerJoined(player: __il::Gc<crate::UnityEngine::InputSystem::PlayerInput>);
            inst fn NotifyPlayerLeft(player: __il::Gc<crate::UnityEngine::InputSystem::PlayerInput>);
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnUnpairedDeviceUsed(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn UpdateSplitScreen();
            inst fn ValidateInputActionAsset();
            inst fn _ctor() = ".ctor";
            inst fn add_onPlayerJoined(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            inst fn add_onPlayerLeft(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            inst fn get_fixedNumberOfSplitScreens() -> i32;
            static fn get_instance() -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInputManager>;
            inst fn get_joinAction() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_joinBehavior() -> crate::UnityEngine::InputSystem::PlayerJoinBehavior;
            inst fn get_joiningEnabled() -> bool;
            inst fn get_maintainAspectRatioInSplitScreen() -> bool;
            inst fn get_maxPlayerCount() -> i32;
            static fn get_messages() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_notificationBehavior() -> crate::UnityEngine::InputSystem::PlayerNotifications;
            inst fn get_playerCount() -> i32;
            inst fn get_playerJoinedEvent() -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInputManager_PlayerJoinedEvent>;
            inst fn get_playerLeftEvent() -> __il::Gc<crate::UnityEngine::InputSystem::PlayerInputManager_PlayerLeftEvent>;
            inst fn get_playerPrefab() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_splitScreen() -> bool;
            inst fn get_splitScreenArea() -> crate::UnityEngine::Rect;
            inst fn remove_onPlayerJoined(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            inst fn remove_onPlayerLeft(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>>>);
            static fn set_instance(value: __il::Gc<crate::UnityEngine::InputSystem::PlayerInputManager>);
            inst fn set_joinAction(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_joinBehavior(value: crate::UnityEngine::InputSystem::PlayerJoinBehavior);
            inst fn set_notificationBehavior(value: crate::UnityEngine::InputSystem::PlayerNotifications);
            inst fn set_playerPrefab(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_splitScreen(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerInputManager+PlayerJoinedEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerInputManager/PlayerJoinedEvent", feature = "UnityEngine+InputSystem+PlayerInputManager+PlayerJoinedEvent")]
    class PlayerInputManager_PlayerJoinedEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerInputManager+PlayerLeftEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerInputManager/PlayerLeftEvent", feature = "UnityEngine+InputSystem+PlayerInputManager+PlayerLeftEvent")]
    class PlayerInputManager_PlayerLeftEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::InputSystem::PlayerInput>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
