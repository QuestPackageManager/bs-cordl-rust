use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap", feature = "UnityEngine+InputSystem+InputActionMap")]
    class InputActionMap: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>,
            crate::System::Collections::IEnumerable,
            crate::System::ICloneable,
            crate::System::IDisposable,
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::InputSystem::IInputActionCollection,
            crate::UnityEngine::InputSystem::IInputActionCollection2,
        }
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Id: __il::Gc<__il::Il2CppString>,
            pub m_Asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>,
            pub m_Actions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>>,
            pub m_Bindings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputBinding>>,
            pub m_BindingsForEachAction: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputBinding>>,
            pub m_ControlsForEachAction: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>,
            pub m_EnabledActionsCount: i32,
            pub m_SingletonAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_MapIndexInState: i32,
            pub m_State: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>,
            pub m_BindingMask: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>,
            pub m_Flags: crate::UnityEngine::InputSystem::InputActionMap_Flags,
            pub m_ParameterOverridesCount: i32,
            pub m_ParameterOverrides: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride>>,
            pub m_Devices: crate::UnityEngine::InputSystem::InputActionMap_DeviceArray,
            pub m_ActionCallbacks: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>>,
            pub m_ActionIndexByNameOrId: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+BindingJson")]
            pub BindingJson = crate::UnityEngine::InputSystem::InputActionMap_BindingJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+BindingOverrideJson")]
            pub BindingOverrideJson = crate::UnityEngine::InputSystem::InputActionMap_BindingOverrideJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+BindingOverrideListJson")]
            pub BindingOverrideListJson = crate::UnityEngine::InputSystem::InputActionMap_BindingOverrideListJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+DeviceArray")]
            pub DeviceArray = crate::UnityEngine::InputSystem::InputActionMap_DeviceArray;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::InputActionMap_Flags;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+ReadActionJson")]
            pub ReadActionJson = crate::UnityEngine::InputSystem::InputActionMap_ReadActionJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+ReadFileJson")]
            pub ReadFileJson = crate::UnityEngine::InputSystem::InputActionMap_ReadFileJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+ReadMapJson")]
            pub ReadMapJson = crate::UnityEngine::InputSystem::InputActionMap_ReadMapJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+WriteActionJson")]
            pub WriteActionJson = crate::UnityEngine::InputSystem::InputActionMap_WriteActionJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+WriteFileJson")]
            pub WriteFileJson = crate::UnityEngine::InputSystem::InputActionMap_WriteFileJson;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionMap+WriteMapJson")]
            pub WriteMapJson = crate::UnityEngine::InputSystem::InputActionMap_WriteMapJson;
        }
        methods {
            inst fn ClearActionLookupTable();
            inst fn ClearCachedActionData(onlyControls: bool);
            inst fn Clone() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>;
            inst fn Contains(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> bool;
            inst fn Disable();
            inst fn Dispose();
            inst fn Enable();
            inst fn FindActionIndex_Guid1(id: crate::System::Guid) -> i32 = "FindActionIndex";
            inst fn FindActionIndex_Il2CppString0(nameOrId: __il::Gc<__il::Il2CppString>) -> i32 = "FindActionIndex";
            inst fn FindAction_Guid1(id: crate::System::Guid) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction> = "FindAction";
            inst fn FindAction_Il2CppString__cordl_bool0(actionNameOrId: __il::Gc<__il::Il2CppString>, throwIfNotFound: bool) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction> = "FindAction";
            inst fn FindBinding(mask: crate::UnityEngine::InputSystem::InputBinding, action: __il::ByRefMut<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>) -> i32;
            inst fn FindBindingRelativeToMap(mask: crate::UnityEngine::InputSystem::InputBinding) -> i32;
            static fn FromJson(json: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputActionMap>>>;
            inst fn GenerateId();
            inst fn GetBindingsForSingleAction(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn GetControlsForSingleAction(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>>;
            inst fn IsUsableWithDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            inst fn LazyResolveBindings(fullResolve: bool) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn OnBindingModified();
            inst fn OnSetupChanged();
            inst fn OnWantToChangeSetup();
            inst fn ResolveBindings();
            inst fn ResolveBindingsIfNecessary() -> bool;
            inst fn SetUpActionLookupTable();
            inst fn SetUpPerActionControlAndBindingArrays();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            inst fn ToJson_1() -> __il::Gc<__il::Il2CppString> = "ToJson";
            static fn ToJson_IEnumerable_1_0(maps: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionMap>>>) -> __il::Gc<__il::Il2CppString> = "ToJson";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UnityEngine_InputSystem_IInputActionCollection2_get_bindings() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputBinding>> = "UnityEngine.InputSystem.IInputActionCollection2.get_bindings";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn add_actionTriggered(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn get_Item(actionNameOrId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_actions() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>;
            inst fn get_asset() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>;
            inst fn get_bindingMask() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn get_bindingResolutionNeedsFullReResolve() -> bool;
            inst fn get_bindings() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn get_bindingsForEachActionInitialized() -> bool;
            inst fn get_controlSchemes() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::InputControlScheme>;
            inst fn get_controlsForEachActionInitialized() -> bool;
            inst fn get_devices() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>;
            inst fn get_enabled() -> bool;
            inst fn get_id() -> crate::System::Guid;
            inst fn get_idDontGenerate() -> crate::System::Guid;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_needToResolveBindings() -> bool;
            inst fn remove_actionTriggered(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn set_bindingMask(value: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>);
            inst fn set_bindingResolutionNeedsFullReResolve(value: bool);
            inst fn set_bindingsForEachActionInitialized(value: bool);
            inst fn set_controlsForEachActionInitialized(value: bool);
            inst fn set_devices(value: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>);
            inst fn set_needToResolveBindings(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+BindingJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/BindingJson", feature = "UnityEngine+InputSystem+InputActionMap+BindingJson")]
    struct InputActionMap_BindingJson {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub id: __il::Gc<__il::Il2CppString>,
            pub path: __il::Gc<__il::Il2CppString>,
            pub interactions: __il::Gc<__il::Il2CppString>,
            pub processors: __il::Gc<__il::Il2CppString>,
            pub groups: __il::Gc<__il::Il2CppString>,
            pub action: __il::Gc<__il::Il2CppString>,
            pub isComposite: bool,
            pub isPartOfComposite: bool,
        }
        methods {
            static fn FromBinding(binding: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBinding>) -> crate::UnityEngine::InputSystem::InputActionMap_BindingJson;
            inst fn ToBinding() -> crate::UnityEngine::InputSystem::InputBinding;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+BindingOverrideJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/BindingOverrideJson", feature = "UnityEngine+InputSystem+InputActionMap+BindingOverrideJson")]
    struct InputActionMap_BindingOverrideJson {
        fields {
            pub action: __il::Gc<__il::Il2CppString>,
            pub id: __il::Gc<__il::Il2CppString>,
            pub path: __il::Gc<__il::Il2CppString>,
            pub interactions: __il::Gc<__il::Il2CppString>,
            pub processors: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn FromBinding_Il2CppString0(binding: crate::UnityEngine::InputSystem::InputBinding, actionName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionMap_BindingOverrideJson = "FromBinding";
            static fn FromBinding_InputBinding1(binding: crate::UnityEngine::InputSystem::InputBinding) -> crate::UnityEngine::InputSystem::InputActionMap_BindingOverrideJson = "FromBinding";
            static fn ToBinding(bindingOverride: crate::UnityEngine::InputSystem::InputActionMap_BindingOverrideJson) -> crate::UnityEngine::InputSystem::InputBinding;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+BindingOverrideListJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/BindingOverrideListJson", feature = "UnityEngine+InputSystem+InputActionMap+BindingOverrideListJson")]
    struct InputActionMap_BindingOverrideListJson {
        fields {
            pub bindings: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::InputActionMap_BindingOverrideJson>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+DeviceArray")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/DeviceArray", feature = "UnityEngine+InputSystem+InputActionMap+DeviceArray")]
    struct InputActionMap_DeviceArray {
        fields {
            pub m_HaveValue: bool,
            pub m_DeviceCount: i32,
            pub m_DeviceArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
        }
        methods {
            inst fn Get() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>;
            inst fn IndexOf(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> i32;
            inst fn Remove(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            inst fn Set(devices: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/Flags")]
    enum InputActionMap_Flags: i32 {
        BindingResolutionNeedsFullReResolve = 2i32,
        BindingsForEachActionInitialized = 8i32,
        ControlsForEachActionInitialized = 4i32,
        NeedToResolveBindings = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+ReadActionJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/ReadActionJson", feature = "UnityEngine+InputSystem+InputActionMap+ReadActionJson")]
    struct InputActionMap_ReadActionJson {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub id: __il::Gc<__il::Il2CppString>,
            pub expectedControlType: __il::Gc<__il::Il2CppString>,
            pub expectedControlLayout: __il::Gc<__il::Il2CppString>,
            pub processors: __il::Gc<__il::Il2CppString>,
            pub interactions: __il::Gc<__il::Il2CppString>,
            pub passThrough: bool,
            pub initialStateCheck: bool,
            pub bindings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_BindingJson>>,
        }
        methods {
            inst fn ToAction(actionName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+ReadFileJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/ReadFileJson", feature = "UnityEngine+InputSystem+InputActionMap+ReadFileJson")]
    struct InputActionMap_ReadFileJson {
        fields {
            pub actions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_ReadActionJson>>,
            pub maps: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_ReadMapJson>>,
        }
        methods {
            inst fn ToMaps() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputActionMap>>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+ReadMapJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/ReadMapJson", feature = "UnityEngine+InputSystem+InputActionMap+ReadMapJson")]
    struct InputActionMap_ReadMapJson {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub id: __il::Gc<__il::Il2CppString>,
            pub actions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_ReadActionJson>>,
            pub bindings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_BindingJson>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+WriteActionJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/WriteActionJson", feature = "UnityEngine+InputSystem+InputActionMap+WriteActionJson")]
    struct InputActionMap_WriteActionJson {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub id: __il::Gc<__il::Il2CppString>,
            pub expectedControlType: __il::Gc<__il::Il2CppString>,
            pub processors: __il::Gc<__il::Il2CppString>,
            pub interactions: __il::Gc<__il::Il2CppString>,
            pub initialStateCheck: bool,
        }
        methods {
            static fn FromAction(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> crate::UnityEngine::InputSystem::InputActionMap_WriteActionJson;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+WriteFileJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/WriteFileJson", feature = "UnityEngine+InputSystem+InputActionMap+WriteFileJson")]
    struct InputActionMap_WriteFileJson {
        fields {
            pub maps: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_WriteMapJson>>,
        }
        methods {
            static fn FromMap(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>) -> crate::UnityEngine::InputSystem::InputActionMap_WriteFileJson;
            static fn FromMaps(maps: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionMap>>>) -> crate::UnityEngine::InputSystem::InputActionMap_WriteFileJson;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionMap+WriteMapJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionMap/WriteMapJson", feature = "UnityEngine+InputSystem+InputActionMap+WriteMapJson")]
    struct InputActionMap_WriteMapJson {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub id: __il::Gc<__il::Il2CppString>,
            pub actions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_WriteActionJson>>,
            pub bindings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionMap_BindingJson>>,
        }
        methods {
            static fn FromMap(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>) -> crate::UnityEngine::InputSystem::InputActionMap_WriteMapJson;
        }
    }
}
