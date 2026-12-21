use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionSetupExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionSetupExtensions", feature = "UnityEngine+InputSystem+InputActionSetupExtensions")]
    class InputActionSetupExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputActionSetupExtensions+BindingSyntax")]
            pub BindingSyntax = crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionSetupExtensions+CompositeSyntax")]
            pub CompositeSyntax = crate::UnityEngine::InputSystem::InputActionSetupExtensions_CompositeSyntax;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionSetupExtensions+ControlSchemeSyntax")]
            pub ControlSchemeSyntax = crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax;
        }
        methods {
            static fn AddAction(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, name: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::InputSystem::InputActionType, binding: __il::Gc<__il::Il2CppString>, interactions: __il::Gc<__il::Il2CppString>, processors: __il::Gc<__il::Il2CppString>, groups: __il::Gc<__il::Il2CppString>, expectedControlLayout: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            static fn AddActionMap_Il2CppString0(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap> = "AddActionMap";
            static fn AddActionMap_InputActionMap1(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>) = "AddActionMap";
            static fn AddBindingInternal(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, binding: crate::UnityEngine::InputSystem::InputBinding, bindingIndex: i32) -> i32;
            static fn AddBinding_InputActionMap_Il2CppString_Guid_Il2CppString_Il2CppString5(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, path: __il::Gc<__il::Il2CppString>, action: crate::System::Guid, interactions: __il::Gc<__il::Il2CppString>, groups: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "AddBinding";
            static fn AddBinding_InputActionMap_Il2CppString_Il2CppString_Il2CppString_Il2CppString_Il2CppString3(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, path: __il::Gc<__il::Il2CppString>, interactions: __il::Gc<__il::Il2CppString>, groups: __il::Gc<__il::Il2CppString>, action: __il::Gc<__il::Il2CppString>, processors: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "AddBinding";
            static fn AddBinding_InputActionMap_Il2CppString_InputAction_Il2CppString_Il2CppString4(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, path: __il::Gc<__il::Il2CppString>, action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, interactions: __il::Gc<__il::Il2CppString>, groups: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "AddBinding";
            static fn AddBinding_InputActionMap_InputBinding6(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, binding: crate::UnityEngine::InputSystem::InputBinding) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "AddBinding";
            static fn AddBinding_InputAction_Il2CppString_Il2CppString_Il2CppString_Il2CppString0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, path: __il::Gc<__il::Il2CppString>, interactions: __il::Gc<__il::Il2CppString>, processors: __il::Gc<__il::Il2CppString>, groups: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "AddBinding";
            static fn AddBinding_InputAction_InputBinding2(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, binding: crate::UnityEngine::InputSystem::InputBinding) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "AddBinding";
            static fn AddBinding_InputAction_InputControl1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "AddBinding";
            static fn AddCompositeBinding(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, composite: __il::Gc<__il::Il2CppString>, interactions: __il::Gc<__il::Il2CppString>, processors: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_CompositeSyntax;
            static fn AddControlScheme_Il2CppString1(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax = "AddControlScheme";
            static fn AddControlScheme_InputControlScheme0(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, controlScheme: crate::UnityEngine::InputSystem::InputControlScheme) = "AddControlScheme";
            static fn ChangeBindingWithGroup(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, group: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            static fn ChangeBindingWithId_Guid1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, id: crate::System::Guid) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "ChangeBindingWithId";
            static fn ChangeBindingWithId_Il2CppString0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, id: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "ChangeBindingWithId";
            static fn ChangeBindingWithPath(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, path: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            static fn ChangeBinding_InputActionMap_i32_2(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, index: i32) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "ChangeBinding";
            static fn ChangeBinding_InputAction_Il2CppString1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "ChangeBinding";
            static fn ChangeBinding_InputAction_InputBinding3(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, _cordl_match: crate::UnityEngine::InputSystem::InputBinding) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "ChangeBinding";
            static fn ChangeBinding_InputAction_i32_0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, index: i32) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "ChangeBinding";
            static fn ChangeCompositeBinding(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, compositeName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            static fn OrWithOptionalDevice(scheme: crate::UnityEngine::InputSystem::InputControlScheme, controlPath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlScheme;
            static fn OrWithRequiredDevice(scheme: crate::UnityEngine::InputSystem::InputControlScheme, controlPath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlScheme;
            static fn RemoveActionMap_Il2CppString1(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, nameOrId: __il::Gc<__il::Il2CppString>) = "RemoveActionMap";
            static fn RemoveActionMap_InputActionMap0(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>) = "RemoveActionMap";
            static fn RemoveAction_InputAction0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) = "RemoveAction";
            static fn RemoveAction_InputActionAsset_Il2CppString1(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, nameOrId: __il::Gc<__il::Il2CppString>) = "RemoveAction";
            static fn RemoveControlScheme(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, name: __il::Gc<__il::Il2CppString>);
            static fn Rename(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, newName: __il::Gc<__il::Il2CppString>);
            static fn WithBindingGroup(scheme: crate::UnityEngine::InputSystem::InputControlScheme, bindingGroup: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlScheme;
            static fn WithDevice(scheme: crate::UnityEngine::InputSystem::InputControlScheme, controlPath: __il::Gc<__il::Il2CppString>, required: bool) -> crate::UnityEngine::InputSystem::InputControlScheme;
            static fn WithOptionalDevice(scheme: crate::UnityEngine::InputSystem::InputControlScheme, controlPath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlScheme;
            static fn WithRequiredDevice(scheme: crate::UnityEngine::InputSystem::InputControlScheme, controlPath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlScheme;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionSetupExtensions+BindingSyntax")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionSetupExtensions/BindingSyntax", feature = "UnityEngine+InputSystem+InputActionSetupExtensions+BindingSyntax")]
    struct InputActionSetupExtensions_BindingSyntax {
        fields {
            pub m_ActionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>,
            pub m_Action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_BindingIndexInMap: i32,
        }
        methods {
            inst fn Erase();
            inst fn InsertPartBinding(partName: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn Iterate(next: bool) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn IterateCompositeBinding(next: bool, compositeName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn IteratePartBinding(next: bool, partName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn NextBinding() -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn NextCompositeBinding(compositeName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn NextPartBinding(partName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn PreviousBinding() -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn PreviousCompositeBinding(compositeName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn PreviousPartBinding(partName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn To(binding: crate::UnityEngine::InputSystem::InputBinding) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn Triggering(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn WithGroup(group: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn WithGroups(groups: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn WithInteraction_1<TInteraction>() -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "WithInteraction";
            inst fn WithInteraction_Il2CppString0(interaction: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "WithInteraction";
            inst fn WithInteractions(interactions: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn WithName(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn WithPath(path: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn WithProcessor_1<TProcessor>() -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "WithProcessor";
            inst fn WithProcessor_Il2CppString0(processor: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax = "WithProcessor";
            inst fn WithProcessors(processors: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_BindingSyntax;
            inst fn _ctor(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, bindingIndexInMap: i32, action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) = ".ctor";
            inst fn get_binding() -> crate::UnityEngine::InputSystem::InputBinding;
            inst fn get_bindingIndex() -> i32;
            inst fn get_valid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionSetupExtensions+CompositeSyntax")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionSetupExtensions/CompositeSyntax", feature = "UnityEngine+InputSystem+InputActionSetupExtensions+CompositeSyntax")]
    struct InputActionSetupExtensions_CompositeSyntax {
        fields {
            pub m_Action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_ActionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>,
            pub m_BindingIndexInMap: i32,
        }
        methods {
            inst fn With(name: __il::Gc<__il::Il2CppString>, binding: __il::Gc<__il::Il2CppString>, groups: __il::Gc<__il::Il2CppString>, processors: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_CompositeSyntax;
            inst fn _ctor(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, compositeIndex: i32) = ".ctor";
            inst fn get_bindingIndex() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputActionSetupExtensions+ControlSchemeSyntax"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionSetupExtensions/ControlSchemeSyntax", feature = "UnityEngine+InputSystem+InputActionSetupExtensions+ControlSchemeSyntax")]
    struct InputActionSetupExtensions_ControlSchemeSyntax {
        fields {
            pub m_Asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>,
            pub m_ControlSchemeIndex: i32,
            pub m_ControlScheme: crate::UnityEngine::InputSystem::InputControlScheme,
        }
        methods {
            inst fn AddDeviceEntry(controlPath: __il::Gc<__il::Il2CppString>, flags: crate::UnityEngine::InputSystem::InputControlScheme_DeviceRequirement_Flags);
            inst fn DeviceTypeToControlPath<TDevice>() -> __il::Gc<__il::Il2CppString>;
            inst fn Done() -> crate::UnityEngine::InputSystem::InputControlScheme;
            inst fn OrWithOptionalDevice_0<TDevice>() -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax = "OrWithOptionalDevice";
            inst fn OrWithOptionalDevice_Il2CppString1(controlPath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax = "OrWithOptionalDevice";
            inst fn OrWithRequiredDevice_0<TDevice>() -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax = "OrWithRequiredDevice";
            inst fn OrWithRequiredDevice_Il2CppString1(controlPath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax = "OrWithRequiredDevice";
            inst fn WithBindingGroup(bindingGroup: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax;
            inst fn WithOptionalDevice_0<TDevice>() -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax = "WithOptionalDevice";
            inst fn WithOptionalDevice_Il2CppString1(controlPath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax = "WithOptionalDevice";
            inst fn WithRequiredDevice_0<TDevice>() -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax = "WithRequiredDevice";
            inst fn WithRequiredDevice_Il2CppString1(controlPath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputActionSetupExtensions_ControlSchemeSyntax = "WithRequiredDevice";
            inst fn _ctor_InputActionAsset_i32_0(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, index: i32) = ".ctor";
            inst fn _ctor_InputControlScheme1(controlScheme: crate::UnityEngine::InputSystem::InputControlScheme) = ".ctor";
        }
    }
}
