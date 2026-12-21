use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputAction")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputAction", feature = "UnityEngine+InputSystem+InputAction")]
    class InputAction: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::IDisposable,
        }
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Type: crate::UnityEngine::InputSystem::InputActionType,
            pub m_ExpectedControlType: __il::Gc<__il::Il2CppString>,
            pub m_Id: __il::Gc<__il::Il2CppString>,
            pub m_Processors: __il::Gc<__il::Il2CppString>,
            pub m_Interactions: __il::Gc<__il::Il2CppString>,
            pub m_SingletonActionBindings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputBinding>>,
            pub m_Flags: crate::UnityEngine::InputSystem::InputAction_ActionFlags,
            pub m_BindingMask: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>,
            pub m_BindingsStartIndex: i32,
            pub m_BindingsCount: i32,
            pub m_ControlStartIndex: i32,
            pub m_ControlCount: i32,
            pub m_ActionIndexInState: i32,
            pub m_ActionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>,
            pub m_OnStarted: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>>,
            pub m_OnCanceled: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>>,
            pub m_OnPerformed: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputAction+ActionFlags")]
            pub ActionFlags = crate::UnityEngine::InputSystem::InputAction_ActionFlags;
            #[cfg(feature = "UnityEngine+InputSystem+InputAction+CallbackContext")]
            pub CallbackContext = crate::UnityEngine::InputSystem::InputAction_CallbackContext;
        }
        methods {
            inst fn ActiveControlIsValid(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> bool;
            inst fn BindingIndexOnActionToBindingIndexOnMap(indexOfBindingOnAction: i32) -> i32;
            inst fn BindingIndexOnMapToBindingIndexOnAction(indexOfBindingOnMap: i32) -> i32;
            inst fn Clone() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn CreateInternalActionMapForSingletonAction();
            inst fn Disable();
            inst fn Dispose();
            inst fn Enable();
            inst fn ExpectedFrame() -> i32;
            inst fn FindEffectiveBindingMask() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn GenerateId();
            inst fn GetControlMagnitude() -> f32;
            inst fn GetOrCreateActionMap() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>;
            inst fn GetTimeoutCompletionPercentage() -> f32;
            inst fn IsInProgress() -> bool;
            inst fn IsPressed() -> bool;
            inst fn MakeSureIdIsInPlace() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_Il2CppString_InputActionType_Il2CppString_Il2CppString_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::InputSystem::InputActionType, binding: __il::Gc<__il::Il2CppString>, interactions: __il::Gc<__il::Il2CppString>, processors: __il::Gc<__il::Il2CppString>, expectedControlType: __il::Gc<__il::Il2CppString>);
            inst fn ReadValue<TValue>() -> TValue;
            inst fn ReadValueAsObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn RequestInitialStateCheckOnEnabledAction();
            inst fn Reset();
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn WasCompletedThisDynamicUpdate() -> bool;
            inst fn WasCompletedThisFrame() -> bool;
            inst fn WasPerformedThisDynamicUpdate() -> bool;
            inst fn WasPerformedThisFrame() -> bool;
            inst fn WasPressedThisDynamicUpdate() -> bool;
            inst fn WasPressedThisFrame() -> bool;
            inst fn WasReleasedThisDynamicUpdate() -> bool;
            inst fn WasReleasedThisFrame() -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_InputActionType_Il2CppString_Il2CppString_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::InputSystem::InputActionType, binding: __il::Gc<__il::Il2CppString>, interactions: __il::Gc<__il::Il2CppString>, processors: __il::Gc<__il::Il2CppString>, expectedControlType: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn add_canceled(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn add_performed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn add_started(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn get_actionMap() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>;
            inst fn get_activeControl() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_activeValueType() -> __il::Gc<crate::System::Type>;
            inst fn get_bindingMask() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn get_bindings() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn get_controls() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>;
            inst fn get_currentState() -> crate::UnityEngine::InputSystem::InputActionState_TriggerState;
            inst fn get_enabled() -> bool;
            inst fn get_expectedControlType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_id() -> crate::System::Guid;
            inst fn get_idDontGenerate() -> crate::System::Guid;
            inst fn get_inProgress() -> bool;
            inst fn get_interactions() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isSingletonAction() -> bool;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_phase() -> crate::UnityEngine::InputSystem::InputActionPhase;
            inst fn get_processors() -> __il::Gc<__il::Il2CppString>;
            inst fn get_triggered() -> bool;
            inst fn get_type() -> crate::UnityEngine::InputSystem::InputActionType;
            inst fn get_wantsInitialStateCheck() -> bool;
            inst fn remove_canceled(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn remove_performed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn remove_started(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn set_bindingMask(value: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>);
            inst fn set_expectedControlType(value: __il::Gc<__il::Il2CppString>);
            inst fn set_wantsInitialStateCheck(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputAction+ActionFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputAction/ActionFlags")]
    enum InputAction_ActionFlags: i32 {
        WantsInitialStateCheck = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputAction+CallbackContext")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputAction/CallbackContext", feature = "UnityEngine+InputSystem+InputAction+CallbackContext")]
    struct InputAction_CallbackContext {
        fields {
            pub m_State: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>,
            pub m_ActionIndex: i32,
        }
        methods {
            inst fn ReadValueAsButton() -> bool;
            inst fn ReadValueAsObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadValue_1<TValue>() -> TValue = "ReadValue";
            inst fn ReadValue_Il2CppObject_i32_0(buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32) = "ReadValue";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_action() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_actionIndex() -> i32;
            inst fn get_bindingIndex() -> i32;
            inst fn get_canceled() -> bool;
            inst fn get_control() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_controlIndex() -> i32;
            inst fn get_duration() -> f64;
            inst fn get_interaction() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_interactionIndex() -> i32;
            inst fn get_performed() -> bool;
            inst fn get_phase() -> crate::UnityEngine::InputSystem::InputActionPhase;
            inst fn get_startTime() -> f64;
            inst fn get_started() -> bool;
            inst fn get_time() -> f64;
            inst fn get_valueSizeInBytes() -> i32;
            inst fn get_valueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
