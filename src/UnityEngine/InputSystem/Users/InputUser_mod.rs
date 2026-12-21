use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUser")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUser", feature = "UnityEngine+InputSystem+Users+InputUser")]
    struct InputUser {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Users::InputUser>,
        }
        fields {
            pub m_Id: u32,
        }
        consts {
            InvalidId: u32 = 0u32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Users+InputUser+CompareDevicesByUserAccount")]
            pub CompareDevicesByUserAccount = crate::UnityEngine::InputSystem::Users::InputUser_CompareDevicesByUserAccount;
            #[cfg(feature = "UnityEngine+InputSystem+Users+InputUser+ControlSchemeChangeSyntax")]
            pub ControlSchemeChangeSyntax = crate::UnityEngine::InputSystem::Users::InputUser_ControlSchemeChangeSyntax;
            #[cfg(feature = "UnityEngine+InputSystem+Users+InputUser+GlobalState")]
            pub GlobalState = crate::UnityEngine::InputSystem::Users::InputUser_GlobalState;
            #[cfg(feature = "UnityEngine+InputSystem+Users+InputUser+OngoingAccountSelection")]
            pub OngoingAccountSelection = crate::UnityEngine::InputSystem::Users::InputUser_OngoingAccountSelection;
            #[cfg(feature = "UnityEngine+InputSystem+Users+InputUser+UserData")]
            pub UserData = crate::UnityEngine::InputSystem::Users::InputUser_UserData;
            #[cfg(feature = "UnityEngine+InputSystem+Users+InputUser+UserFlags")]
            pub UserFlags = crate::UnityEngine::InputSystem::Users::InputUser_UserFlags;
        }
        methods {
            inst fn ActivateControlSchemeInternal(userIndex: i32, scheme: crate::UnityEngine::InputSystem::InputControlScheme);
            inst fn ActivateControlScheme_Il2CppString0(schemeName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Users::InputUser_ControlSchemeChangeSyntax = "ActivateControlScheme";
            inst fn ActivateControlScheme_InputControlScheme1(scheme: crate::UnityEngine::InputSystem::InputControlScheme) -> crate::UnityEngine::InputSystem::Users::InputUser_ControlSchemeChangeSyntax = "ActivateControlScheme";
            static fn AddDeviceToUser(userIndex: i32, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, asLostDevice: bool, dontUpdateControlScheme: bool);
            static fn AddUser() -> i32;
            inst fn AssociateActionsWithUser(actions: __il::Gc<crate::UnityEngine::InputSystem::IInputActionCollection>);
            static fn CreateUserWithoutPairedDevices() -> crate::UnityEngine::InputSystem::Users::InputUser;
            static fn DisposeAndResetGlobalState();
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputUser0(other: crate::UnityEngine::InputSystem::Users::InputUser) -> bool = "Equals";
            inst fn FindControlScheme(schemeName: __il::Gc<__il::Il2CppString>, scheme: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlScheme>);
            static fn FindLostDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, startIndex: i32) -> i32;
            static fn FindUserByAccount(platformUserAccountHandle: crate::UnityEngine::InputSystem::Users::InputUserAccountHandle) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Users::InputUser>;
            static fn FindUserPairedToDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Users::InputUser>;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetUnpairedInputDevices_0() -> crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>> = "GetUnpairedInputDevices";
            static fn GetUnpairedInputDevices_ByRefMut1(list: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>) -> i32 = "GetUnpairedInputDevices";
            static fn HookIntoActionChange();
            static fn HookIntoDeviceChange();
            static fn HookIntoEvents();
            static fn InitiateUserAccountSelection(userIndex: i32, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, options: crate::UnityEngine::InputSystem::Users::InputUserPairingOptions) -> bool;
            static fn InitiateUserAccountSelectionAtPlatformLevel(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            static fn Notify(userIndex: i32, change: crate::UnityEngine::InputSystem::Users::InputUserChange, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            static fn OnActionChange(obj: __il::Gc<__il::Il2CppObject>, change: crate::UnityEngine::InputSystem::InputActionChange);
            static fn OnDeviceChange(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, change: crate::UnityEngine::InputSystem::InputDeviceChange);
            static fn OnEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            static fn PerformPairingWithDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, user: crate::UnityEngine::InputSystem::Users::InputUser, options: crate::UnityEngine::InputSystem::Users::InputUserPairingOptions) -> crate::UnityEngine::InputSystem::Users::InputUser;
            static fn QueryPairedPlatformUserAccount(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, platformAccountHandle: __il::ByRefMut<crate::System::Nullable_1<crate::UnityEngine::InputSystem::Users::InputUserAccountHandle>>, platformAccountName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, platformAccountId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> i64;
            static fn RemoveDeviceFromUser(userIndex: i32, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, asLostDevice: bool);
            static fn RemoveLostDevicesForUser(userIndex: i32);
            static fn RemoveUser(userIndex: i32);
            static fn ResetGlobals();
            static fn SaveAndResetState() -> __il::Gc<crate::UnityEngine::InputSystem::Utilities::ISavedState>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryFindControlScheme(schemeName: __il::Gc<__il::Il2CppString>, scheme: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlScheme>) -> bool;
            static fn TryFindUserIndex_InputDevice2(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> i32 = "TryFindUserIndex";
            static fn TryFindUserIndex_InputUserAccountHandle1(platformHandle: crate::UnityEngine::InputSystem::Users::InputUserAccountHandle) -> i32 = "TryFindUserIndex";
            static fn TryFindUserIndex_u32_0(userId: u32) -> i32 = "TryFindUserIndex";
            static fn UnhookFromActionChange();
            static fn UnhookFromDeviceChange();
            static fn UnhookFromDeviceStateChange();
            inst fn UnpairDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn UnpairDevices();
            inst fn UnpairDevicesAndRemoveUser();
            static fn UpdateControlSchemeMatch(userIndex: i32, autoPairMissing: bool);
            static fn UpdatePlatformUserAccount(userIndex: i32, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> i64;
            static fn add_onChange(value: __il::Gc<crate::System::Action_3<crate::UnityEngine::InputSystem::Users::InputUser, crate::UnityEngine::InputSystem::Users::InputUserChange, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>);
            static fn add_onPrefilterUnpairedDeviceActivity(value: __il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, bool>>);
            static fn add_onUnpairedDeviceUsed(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>);
            inst fn get_actions() -> __il::Gc<crate::UnityEngine::InputSystem::IInputActionCollection>;
            static fn get_all() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Users::InputUser>;
            inst fn get_controlScheme() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputControlScheme>;
            inst fn get_controlSchemeMatch() -> crate::UnityEngine::InputSystem::InputControlScheme_MatchResult;
            inst fn get_hasMissingRequiredDevices() -> bool;
            inst fn get_id() -> u32;
            inst fn get_index() -> i32;
            static fn get_listenForUnpairedDeviceActivity() -> i32;
            inst fn get_lostDevices() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>;
            inst fn get_pairedDevices() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>;
            inst fn get_platformUserAccountHandle() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Users::InputUserAccountHandle>;
            inst fn get_platformUserAccountId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_platformUserAccountName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_valid() -> bool;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::Users::InputUser, right: crate::UnityEngine::InputSystem::Users::InputUser) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::Users::InputUser, right: crate::UnityEngine::InputSystem::Users::InputUser) -> bool;
            static fn remove_onChange(value: __il::Gc<crate::System::Action_3<crate::UnityEngine::InputSystem::Users::InputUser, crate::UnityEngine::InputSystem::Users::InputUserChange, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>);
            static fn remove_onPrefilterUnpairedDeviceActivity(value: __il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, bool>>);
            static fn remove_onUnpairedDeviceUsed(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>);
            static fn set_listenForUnpairedDeviceActivity(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUser+CompareDevicesByUserAccount")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUser/CompareDevicesByUserAccount", feature = "UnityEngine+InputSystem+Users+InputUser+CompareDevicesByUserAccount")]
    struct InputUser_CompareDevicesByUserAccount {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>,
        }
        fields {
            pub platformUserAccountHandle: crate::UnityEngine::InputSystem::Users::InputUserAccountHandle,
        }
        methods {
            inst fn Compare(x: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, y: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> i32;
            static fn GetUserAccountHandleForDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Users::InputUserAccountHandle>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUser+ControlSchemeChangeSyntax")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUser/ControlSchemeChangeSyntax", feature = "UnityEngine+InputSystem+Users+InputUser+ControlSchemeChangeSyntax")]
    struct InputUser_ControlSchemeChangeSyntax {
        fields {
            pub m_UserIndex: i32,
        }
        methods {
            inst fn AndPairRemainingDevices() -> crate::UnityEngine::InputSystem::Users::InputUser_ControlSchemeChangeSyntax;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUser+GlobalState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUser/GlobalState", feature = "UnityEngine+InputSystem+Users+InputUser+GlobalState")]
    struct InputUser_GlobalState {
        fields {
            pub pairingStateVersion: i32,
            pub lastUserId: u32,
            pub allUserCount: i32,
            pub allPairedDeviceCount: i32,
            pub allLostDeviceCount: i32,
            pub allUsers: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Users::InputUser>>,
            pub allUserData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Users::InputUser_UserData>>,
            pub allPairedDevices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
            pub allLostDevices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
            pub ongoingAccountSelections: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::UnityEngine::InputSystem::Users::InputUser_OngoingAccountSelection>,
            pub onChange: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_3<crate::UnityEngine::InputSystem::Users::InputUser, crate::UnityEngine::InputSystem::Users::InputUserChange, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>>,
            pub onUnpairedDeviceUsed: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>>,
            pub onPreFilterUnpairedDeviceUsed: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, bool>>>,
            pub actionChangeDelegate: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, crate::UnityEngine::InputSystem::InputActionChange>>,
            pub onDeviceChangeDelegate: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::InputDeviceChange>>,
            pub onEventDelegate: __il::Gc<crate::System::Action_2<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
            pub onActionChangeHooked: bool,
            pub onDeviceChangeHooked: bool,
            pub onEventHooked: bool,
            pub listenForUnpairedDeviceActivity: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUser+OngoingAccountSelection")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUser/OngoingAccountSelection", feature = "UnityEngine+InputSystem+Users+InputUser+OngoingAccountSelection")]
    struct InputUser_OngoingAccountSelection {
        fields {
            pub device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
            pub userId: u32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUser+UserData")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUser/UserData", feature = "UnityEngine+InputSystem+Users+InputUser+UserData")]
    struct InputUser_UserData {
        fields {
            pub platformUserAccountHandle: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Users::InputUserAccountHandle>,
            pub platformUserAccountName: __il::Gc<__il::Il2CppString>,
            pub platformUserAccountId: __il::Gc<__il::Il2CppString>,
            pub deviceCount: i32,
            pub deviceStartIndex: i32,
            pub actions: __il::Gc<crate::UnityEngine::InputSystem::IInputActionCollection>,
            pub controlScheme: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputControlScheme>,
            pub controlSchemeMatch: crate::UnityEngine::InputSystem::InputControlScheme_MatchResult,
            pub lostDeviceCount: i32,
            pub lostDeviceStartIndex: i32,
            pub flags: crate::UnityEngine::InputSystem::Users::InputUser_UserFlags,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUser+UserFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUser/UserFlags")]
    enum InputUser_UserFlags: i32 {
        BindToAllDevices = 1i32,
        UserAccountSelectionInProgress = 2i32,
    }
}
