use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlScheme")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlScheme", feature = "UnityEngine+InputSystem+InputControlScheme")]
    struct InputControlScheme {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::InputControlScheme>,
        }
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_BindingGroup: __il::Gc<__il::Il2CppString>,
            pub m_DeviceRequirements: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputControlScheme+DeviceRequirement")]
            pub DeviceRequirement = crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlScheme+MatchResult")]
            pub MatchResult = crate::UnityEngine::InputSystem::InputControlScheme_MatchResult;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlScheme+SchemeJson")]
            pub SchemeJson = crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputControlScheme0(other: crate::UnityEngine::InputSystem::InputControlScheme) -> bool = "Equals";
            static fn FindControlSchemeForDevice<TSchemes>(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, schemes: TSchemes) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputControlScheme>;
            static fn FindControlSchemeForDevices_ByRefMut_ByRefMut_InputDevice__cordl_bool1<TDevices, TSchemes>(devices: TDevices, schemes: TSchemes, controlScheme: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlScheme>, matchResult: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlScheme_MatchResult>, mustIncludeDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, allowUnsuccessfulMatch: bool) -> bool = "FindControlSchemeForDevices";
            static fn FindControlSchemeForDevices_InputDevice__cordl_bool0<TDevices, TSchemes>(devices: TDevices, schemes: TSchemes, mustIncludeDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, allowUnsuccesfulMatch: bool) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputControlScheme> = "FindControlSchemeForDevices";
            virtual(2) fn GetHashCode() -> i32;
            inst fn PickDevicesFrom<TDevices>(devices: TDevices, favorDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> crate::UnityEngine::InputSystem::InputControlScheme_MatchResult;
            inst fn SetNameAndBindingGroup(name: __il::Gc<__il::Il2CppString>, bindingGroup: __il::Gc<__il::Il2CppString>);
            inst fn SupportsDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, devices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement>>, bindingGroup: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_bindingGroup() -> __il::Gc<__il::Il2CppString>;
            inst fn get_deviceRequirements() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::InputControlScheme, right: crate::UnityEngine::InputSystem::InputControlScheme) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::InputControlScheme, right: crate::UnityEngine::InputSystem::InputControlScheme) -> bool;
            inst fn set_bindingGroup(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlScheme+DeviceRequirement")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlScheme/DeviceRequirement", feature = "UnityEngine+InputSystem+InputControlScheme+DeviceRequirement")]
    struct InputControlScheme_DeviceRequirement {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement>,
        }
        fields {
            pub m_ControlPath: __il::Gc<__il::Il2CppString>,
            pub m_Flags: crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement_Flags,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputControlScheme+DeviceRequirement+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement_Flags;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputControlScheme_DeviceRequirement0(other: crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_controlPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isAND() -> bool;
            inst fn get_isOR() -> bool;
            inst fn get_isOptional() -> bool;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement, right: crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement, right: crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement) -> bool;
            inst fn set_controlPath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_isAND(value: bool);
            inst fn set_isOR(value: bool);
            inst fn set_isOptional(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlScheme+DeviceRequirement+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlScheme/DeviceRequirement/Flags")]
    enum InputControlScheme_DeviceRequirement_Flags: i32 {
        None = 0i32,
        Optional = 1i32,
        Or = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlScheme+MatchResult")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlScheme/MatchResult", feature = "UnityEngine+InputSystem+InputControlScheme+MatchResult")]
    struct InputControlScheme_MatchResult {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputControlScheme_MatchResult_Match>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        fields {
            pub m_Result: crate::UnityEngine::InputSystem::InputControlScheme_MatchResult_Result,
            pub m_Score: f32,
            pub m_Devices: crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>,
            pub m_Controls: crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>,
            pub m_Requirements: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputControlScheme+MatchResult+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::InputControlScheme_MatchResult_Enumerator;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlScheme+MatchResult+Match")]
            pub Match = crate::UnityEngine::InputSystem::InputControlScheme_MatchResult_Match;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlScheme+MatchResult+Result")]
            pub Result = crate::UnityEngine::InputSystem::InputControlScheme_MatchResult_Result;
        }
        methods {
            inst fn Dispose();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::InputControlScheme_MatchResult_Match>>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn get_Item(index: i32) -> crate::UnityEngine::InputSystem::InputControlScheme_MatchResult_Match;
            inst fn get_devices() -> crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>;
            inst fn get_hasMissingOptionalDevices() -> bool;
            inst fn get_hasMissingRequiredDevices() -> bool;
            inst fn get_isSuccessfulMatch() -> bool;
            inst fn get_score() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlScheme+MatchResult+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlScheme/MatchResult/Enumerator", feature = "UnityEngine+InputSystem+InputControlScheme+MatchResult+Enumerator")]
    struct InputControlScheme_MatchResult_Enumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::InputControlScheme_MatchResult_Match>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Index: i32,
            pub m_Requirements: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement>>,
            pub m_Controls: crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn get_Current() -> crate::UnityEngine::InputSystem::InputControlScheme_MatchResult_Match;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlScheme+MatchResult+Match")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlScheme/MatchResult/Match", feature = "UnityEngine+InputSystem+InputControlScheme+MatchResult+Match")]
    struct InputControlScheme_MatchResult_Match {
        fields {
            pub m_RequirementIndex: i32,
            pub m_Requirements: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement>>,
            pub m_Controls: crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>,
        }
        methods {
            inst fn get_control() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_device() -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn get_isOptional() -> bool;
            inst fn get_requirement() -> crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement;
            inst fn get_requirementIndex() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlScheme+MatchResult+Result")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlScheme/MatchResult/Result")]
    enum InputControlScheme_MatchResult_Result: i32 {
        AllSatisfied = 0i32,
        MissingOptional = 2i32,
        MissingRequired = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlScheme+SchemeJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlScheme/SchemeJson", feature = "UnityEngine+InputSystem+InputControlScheme+SchemeJson")]
    struct InputControlScheme_SchemeJson {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub bindingGroup: __il::Gc<__il::Il2CppString>,
            pub devices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson_DeviceJson>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputControlScheme+SchemeJson+DeviceJson")]
            pub DeviceJson = crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson_DeviceJson;
        }
        methods {
            static fn ToJson_Il2CppArray1(schemes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson>> = "ToJson";
            static fn ToJson_InputControlScheme0(scheme: crate::UnityEngine::InputSystem::InputControlScheme) -> crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson = "ToJson";
            inst fn ToScheme() -> crate::UnityEngine::InputSystem::InputControlScheme;
            static fn ToSchemes(schemes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlScheme+SchemeJson+DeviceJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlScheme/SchemeJson/DeviceJson", feature = "UnityEngine+InputSystem+InputControlScheme+SchemeJson+DeviceJson")]
    struct InputControlScheme_SchemeJson_DeviceJson {
        fields {
            pub devicePath: __il::Gc<__il::Il2CppString>,
            pub isOptional: bool,
            pub isOR: bool,
        }
        methods {
            static fn From(requirement: crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement) -> crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson_DeviceJson;
            inst fn ToDeviceEntry() -> crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement;
        }
    }
}
