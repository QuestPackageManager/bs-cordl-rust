use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionAsset", feature = "UnityEngine+InputSystem+InputActionAsset")]
    class InputActionAsset: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>,
            crate::System::Collections::IEnumerable,
            crate::UnityEngine::InputSystem::IInputActionCollection,
            crate::UnityEngine::InputSystem::IInputActionCollection2,
        }
        fields {
            pub m_ActionMaps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputActionMap>>>,
            pub m_ControlSchemes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme>>,
            pub m_IsProjectWide: bool,
            pub m_SharedStateForAllMaps: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>,
            pub m_BindingMask: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>,
            pub m_ParameterOverridesCount: i32,
            pub m_ParameterOverrides: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride>>,
            pub m_Devices: crate::UnityEngine::InputSystem::InputActionMap_DeviceArray,
        }
        consts {
            Extension: &'static str = "inputactions";
            kDefaultAssetLayoutJson: &'static str = "{}";
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputActionAsset+JsonVersion")]
            pub JsonVersion = crate::UnityEngine::InputSystem::InputActionAsset_JsonVersion;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionAsset+ReadFileJson")]
            pub ReadFileJson = crate::UnityEngine::InputSystem::InputActionAsset_ReadFileJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionAsset+WriteFileJson")]
            pub WriteFileJson = crate::UnityEngine::InputSystem::InputActionAsset_WriteFileJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionAsset+WriteFileJsonNoName")]
            pub WriteFileJsonNoName = crate::UnityEngine::InputSystem::InputActionAsset_WriteFileJsonNoName;
        }
        methods {
            inst fn Contains(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> bool;
            inst fn Disable();
            inst fn Enable();
            inst fn FindActionMap_Guid1(id: crate::System::Guid) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap> = "FindActionMap";
            inst fn FindActionMap_Il2CppString__cordl_bool0(nameOrId: __il::Gc<__il::Il2CppString>, throwIfNotFound: bool) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap> = "FindActionMap";
            inst fn FindAction_Guid1(guid: crate::System::Guid) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction> = "FindAction";
            inst fn FindAction_Il2CppString__cordl_bool0(actionNameOrId: __il::Gc<__il::Il2CppString>, throwIfNotFound: bool) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction> = "FindAction";
            inst fn FindBinding(mask: crate::UnityEngine::InputSystem::InputBinding, action: __il::ByRefMut<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>) -> i32;
            inst fn FindControlScheme(name: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputControlScheme>;
            inst fn FindControlSchemeIndex(name: __il::Gc<__il::Il2CppString>) -> i32;
            static fn FromJson(json: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>>;
            inst fn IsEmpty() -> bool;
            inst fn IsUsableWithDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            inst fn LoadFromJson(json: __il::Gc<__il::Il2CppString>);
            inst fn MarkAsDirty();
            inst fn MigrateJson(parsedJson: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionAsset_ReadFileJson>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnSetupChanged();
            inst fn OnWantToChangeSetup();
            inst fn ReResolveIfNecessary(fullResolve: bool);
            inst fn ResolveBindingsIfNecessary();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToJson() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_Item(actionNameOrId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_actionMaps() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionMap>>;
            inst fn get_bindingMask() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn get_bindings() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputBinding>>;
            inst fn get_controlSchemes() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::InputControlScheme>;
            inst fn get_devices() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>;
            inst fn get_enabled() -> bool;
            inst fn set_bindingMask(value: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>);
            inst fn set_devices(value: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionAsset+JsonVersion")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionAsset/JsonVersion", feature = "UnityEngine+InputSystem+InputActionAsset+JsonVersion")]
    class InputActionAsset_JsonVersion: __il::Il2CppObject {
        consts {
            Current: i32 = 1i32;
            Version0: i32 = 0i32;
            Version1: i32 = 1i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionAsset+ReadFileJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionAsset/ReadFileJson", feature = "UnityEngine+InputSystem+InputActionAsset+ReadFileJson")]
    struct InputActionAsset_ReadFileJson {
        fields {
            pub version: i32,
            pub name: __il::Gc<__il::Il2CppString>,
            pub maps: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_ReadMapJson>>,
            pub controlSchemes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson>>,
        }
        methods {
            inst fn ToAsset(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionAsset+WriteFileJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionAsset/WriteFileJson", feature = "UnityEngine+InputSystem+InputActionAsset+WriteFileJson")]
    struct InputActionAsset_WriteFileJson {
        fields {
            pub version: i32,
            pub name: __il::Gc<__il::Il2CppString>,
            pub maps: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_WriteMapJson>>,
            pub controlSchemes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionAsset+WriteFileJsonNoName")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionAsset/WriteFileJsonNoName", feature = "UnityEngine+InputSystem+InputActionAsset+WriteFileJsonNoName")]
    struct InputActionAsset_WriteFileJsonNoName {
        fields {
            pub maps: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_WriteMapJson>>,
            pub controlSchemes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputControlScheme_SchemeJson>>,
        }
    }
}
