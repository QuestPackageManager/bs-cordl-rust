use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState", feature = "UnityEngine+InputSystem+InputActionState")]
    class InputActionState: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::IDisposable,
            crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor,
        }
        fields {
            pub maps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputActionMap>>>,
            pub controls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>,
            pub interactions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub processors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputProcessor>>>,
            pub composites: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputBindingComposite>>>,
            pub totalProcessorCount: i32,
            pub memory: crate::UnityEngine::InputSystem::InputActionState_UnmanagedMemory,
            pub m_OnBeforeUpdateHooked: bool,
            pub m_OnAfterUpdateHooked: bool,
            pub m_InProcessControlStateChange: bool,
            pub m_Suppressed: bool,
            pub m_CurrentlyProcessingThisEvent: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
            pub m_OnBeforeUpdateDelegate: __il::Gc<crate::System::Action>,
            pub m_OnAfterUpdateDelegate: __il::Gc<crate::System::Action>,
        }
        consts {
            kInvalidIndex: i32 = -1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputActionState+ActionMapIndices")]
            pub ActionMapIndices = crate::UnityEngine::InputSystem::InputActionState_ActionMapIndices;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionState+BindingState")]
            pub BindingState = crate::UnityEngine::InputSystem::InputActionState_BindingState;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionState+GlobalState")]
            pub GlobalState = crate::UnityEngine::InputSystem::InputActionState_GlobalState;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionState+InteractionState")]
            pub InteractionState = crate::UnityEngine::InputSystem::InputActionState_InteractionState;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionState+TriggerState")]
            pub TriggerState = crate::UnityEngine::InputSystem::InputActionState_TriggerState;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionState+UnmanagedMemory")]
            pub UnmanagedMemory = crate::UnityEngine::InputSystem::InputActionState_UnmanagedMemory;
        }
        methods {
            inst fn AddToGlobalList();
            inst fn ApplyProcessors<TValue>(bindingIndex: i32, value: TValue, controlOfType: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>) -> TValue;
            inst fn CallActionListeners(actionIndex: i32, actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, phase: crate::UnityEngine::InputSystem::InputActionPhase, listeners: __il::ByRefMut<crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>>>, callbackName: __il::Gc<__il::Il2CppString>);
            inst fn CanUseDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            inst fn ChangePhaseOfAction(newPhase: crate::UnityEngine::InputSystem::InputActionPhase, trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>, phaseAfterPerformedOrCanceled: crate::UnityEngine::InputSystem::InputActionPhase) -> bool;
            inst fn ChangePhaseOfActionInternal(actionIndex: i32, actionState: __il::Gc<__il::Il2CppObject>, newPhase: crate::UnityEngine::InputSystem::InputActionPhase, trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>, isDisablingAction: bool);
            inst fn ChangePhaseOfInteraction(newPhase: crate::UnityEngine::InputSystem::InputActionPhase, trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>, phaseAfterPerformed: crate::UnityEngine::InputSystem::InputActionPhase, phaseAfterCanceled: crate::UnityEngine::InputSystem::InputActionPhase, processNextInteractionOnCancel: bool);
            inst fn ClaimDataFrom(resolver: crate::UnityEngine::InputSystem::InputBindingResolver);
            inst fn Clone() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionState>;
            static fn CompactGlobalList();
            inst fn ComputeControlGroupingIfNecessary();
            static fn DeferredResolutionOfBindings();
            inst fn Destroy(isFinalizing: bool);
            static fn DestroyAllActionMapStates();
            static fn DisableAllActions_1() = "DisableAllActions";
            inst fn DisableAllActions_InputActionMap0(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>) = "DisableAllActions";
            inst fn DisableControls_InputAction1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) = "DisableControls";
            inst fn DisableControls_InputActionMap0(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>) = "DisableControls";
            inst fn DisableControls_i32_i32_i32_2(mapIndex: i32, controlStartIndex: i32, numControls: i32) = "DisableControls";
            inst fn DisableSingleAction(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>);
            inst fn Dispose();
            inst fn EnableAllActions(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>);
            inst fn EnableControls_InputAction1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) = "EnableControls";
            inst fn EnableControls_InputActionMap0(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>) = "EnableControls";
            inst fn EnableControls_i32_i32_i32_2(mapIndex: i32, controlStartIndex: i32, numControls: i32) = "EnableControls";
            inst fn EnableSingleAction(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>);
            inst fn EvaluateCompositePartMagnitude(bindingIndex: i32, partNumber: i32) -> f32;
            inst fn FetchActionState(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> crate::UnityEngine::InputSystem::InputActionState_TriggerState as __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>;
            inst fn FetchMapIndices(map: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>) -> crate::UnityEngine::InputSystem::InputActionState_ActionMapIndices;
            virtual(1) fn Finalize();
            static fn FindAllEnabledActions(result: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>>) -> i32;
            inst fn FindControlIndexOnBinding(bindingIndex: i32, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> i32;
            inst fn FinishBindingCompositeSetups();
            inst fn FinishBindingResolution(hasEnabledActions: bool, oldMemory: crate::UnityEngine::InputSystem::InputActionState_UnmanagedMemory, activeControls: crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>, isFullResolve: bool);
            inst fn GetActionBindingStartIndexAndCount(actionIndex: i32, bindingCount: __il::ByRefMut<u16>) -> u16;
            inst fn GetActionMap(bindingIndex: i32) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>;
            inst fn GetActionOrNoneString(trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetActionOrNull_ByRefMut1(trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction> = "GetActionOrNull";
            inst fn GetActionOrNull_i32_0(bindingIndex: i32) -> __il::Gc<crate::UnityEngine::InputSystem::InputAction> = "GetActionOrNull";
            inst fn GetBinding(bindingIndex: i32) -> crate::UnityEngine::InputSystem::InputBinding as __il::ByRefMut<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn GetBindingIndexInMap(bindingIndex: i32) -> i32;
            inst fn GetBindingIndexInState(mapIndex: i32, bindingIndexInMap: i32) -> i32;
            inst fn GetBindingState(bindingIndex: i32) -> crate::UnityEngine::InputSystem::InputActionState_BindingState as __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_BindingState>;
            static fn GetComplexityFromMonitorIndex(mapControlAndBindingIndex: i64) -> i32;
            inst fn GetCompositePartPressTime(bindingIndex: i32, partNumber: i32) -> f64;
            inst fn GetControl(trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn GetInteractionOrNull(trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetValueSizeInBytes(bindingIndex: i32, controlIndex: i32) -> i32;
            inst fn GetValueType(bindingIndex: i32, controlIndex: i32) -> __il::Gc<crate::System::Type>;
            inst fn HasEnabledActions() -> bool;
            inst fn HookOnBeforeUpdate();
            inst fn Initialize(resolver: crate::UnityEngine::InputSystem::InputBindingResolver);
            inst fn IsActionBoundToControlFromDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, actionIndex: i32) -> bool;
            inst fn IsActiveControl(bindingIndex: i32, controlIndex: i32) -> bool;
            static fn IsActuated(trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>, threshold: f32) -> bool;
            inst fn IsConflictingInput(trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>, actionIndex: i32) -> bool;
            inst fn IsControlEnabled(controlIndex: i32) -> bool;
            inst fn IsUsingDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            ctor fn New();
            static fn NotifyListenersOfActionChange_Il2CppObject1(change: crate::UnityEngine::InputSystem::InputActionChange, actionOrMapOrAsset: __il::Gc<__il::Il2CppObject>) = "NotifyListenersOfActionChange";
            inst fn NotifyListenersOfActionChange_InputActionChange0(change: crate::UnityEngine::InputSystem::InputActionChange) = "NotifyListenersOfActionChange";
            inst fn OnBeforeInitialUpdate();
            static fn OnDeviceChange(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, change: crate::UnityEngine::InputSystem::InputDeviceChange);
            inst fn PrepareForBindingReResolution(needFullResolve: bool, activeControls: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>, hasEnabledActions: __il::ByRefMut<bool>);
            inst fn ProcessButtonState(trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>, actionIndex: i32, bindingStatePtr: __il::Gc<__il::Il2CppObject>);
            inst fn ProcessControlStateChange(mapIndex: i32, controlIndex: i32, bindingIndex: i32, _cordl_time: f64, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn ProcessDefaultInteraction(trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>, actionIndex: i32);
            inst fn ProcessInteractions(trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>, interactionStartIndex: i32, interactionCount: i32);
            inst fn ProcessTimeout(_cordl_time: f64, mapIndex: i32, controlIndex: i32, bindingIndex: i32, interactionIndex: i32);
            inst fn ReadCompositePartValueAsObject(bindingIndex: i32, partNumber: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadCompositePartValue_ByRefMut_TComparer0<TValue, TComparer>(bindingIndex: i32, partNumber: i32, buttonValuePtr: __il::Gc<__il::Il2CppObject>, controlIndex: __il::ByRefMut<i32>, comparer: TComparer) -> TValue = "ReadCompositePartValue";
            inst fn ReadCompositePartValue_i32_1(bindingIndex: i32, partNumber: i32, buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32) -> bool = "ReadCompositePartValue";
            inst fn ReadValueAsButton(bindingIndex: i32, controlIndex: i32) -> bool;
            inst fn ReadValueAsObject(bindingIndex: i32, controlIndex: i32, ignoreComposites: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadValue_Il2CppObject_i32__cordl_bool0(bindingIndex: i32, controlIndex: i32, buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32, ignoreComposites: bool) = "ReadValue";
            inst fn ReadValue__cordl_bool1<TValue>(bindingIndex: i32, controlIndex: i32, ignoreComposites: bool) -> TValue = "ReadValue";
            inst fn RemoveMapFromGlobalList();
            inst fn ResetActionState(actionIndex: i32, toPhase: crate::UnityEngine::InputSystem::InputActionPhase, hardReset: bool);
            inst fn ResetActionStatesDrivenBy(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            static fn ResetGlobals();
            inst fn ResetInteractionState(interactionIndex: i32);
            inst fn ResetInteractionStateAndCancelIfNecessary(mapIndex: i32, bindingIndex: i32, interactionIndex: i32, phaseAfterCanceled: crate::UnityEngine::InputSystem::InputActionPhase);
            inst fn RestoreActionStatesAfterReResolvingBindings(oldState: crate::UnityEngine::InputSystem::InputActionState_UnmanagedMemory, activeControls: crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>, isFullResolve: bool);
            static fn SaveAndResetState() -> __il::Gc<crate::UnityEngine::InputSystem::Utilities::ISavedState>;
            inst fn SetControlEnabled(controlIndex: i32, state: bool);
            inst fn SetInitialStateCheckPending_Il2CppObject1(bindingStatePtr: __il::Gc<__il::Il2CppObject>, value: bool) = "SetInitialStateCheckPending";
            inst fn SetInitialStateCheckPending_i32_0(actionIndex: i32, value: bool) = "SetInitialStateCheckPending";
            inst fn SetTotalTimeoutCompletionTime(seconds: f32, trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>);
            static fn ShouldIgnoreInputOnCompositeBinding(binding: __il::Gc<__il::Il2CppObject>, eventPtr: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn SplitUpMapAndControlAndBindingIndex(mapControlAndBindingIndex: i64, mapIndex: __il::ByRefMut<i32>, controlIndex: __il::ByRefMut<i32>, bindingIndex: __il::ByRefMut<i32>);
            inst fn StartTimeout(seconds: f32, trigger: __il::ByRefMut<crate::UnityEngine::InputSystem::InputActionState_TriggerState>);
            inst fn StopTimeout(interactionIndex: i32);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            inst fn ToCombinedMapAndControlAndBindingIndex(mapIndex: i32, controlIndex: i32, bindingIndex: i32) -> i64;
            inst fn UnhookOnBeforeUpdate();
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateChangeMonitor_NotifyControlStateChanged(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, mapControlAndBindingIndex: i64) = "UnityEngine.InputSystem.LowLevel.IInputStateChangeMonitor.NotifyControlStateChanged";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateChangeMonitor_NotifyTimerExpired(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, mapControlAndBindingIndex: i64, interactionIndex: i32) = "UnityEngine.InputSystem.LowLevel.IInputStateChangeMonitor.NotifyTimerExpired";
            inst fn _ctor() = ".ctor";
            inst fn get_IsSuppressed() -> bool;
            inst fn get_actionStates() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_bindingStates() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_controlGroupingAndComplexity() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_controlIndexToBindingIndex() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_controlMagnitudes() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_enabledControls() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_interactionStates() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_isProcessingControlStateChange() -> bool;
            inst fn get_mapIndices() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_totalActionCount() -> i32;
            inst fn get_totalBindingCount() -> i32;
            inst fn get_totalCompositeCount() -> i32;
            inst fn get_totalControlCount() -> i32;
            inst fn get_totalInteractionCount() -> i32;
            inst fn get_totalMapCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState+ActionMapIndices")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState/ActionMapIndices", feature = "UnityEngine+InputSystem+InputActionState+ActionMapIndices")]
    struct InputActionState_ActionMapIndices {
        fields {
            pub actionStartIndex: i32,
            pub actionCount: i32,
            pub controlStartIndex: i32,
            pub controlCount: i32,
            pub bindingStartIndex: i32,
            pub bindingCount: i32,
            pub interactionStartIndex: i32,
            pub interactionCount: i32,
            pub processorStartIndex: i32,
            pub processorCount: i32,
            pub compositeStartIndex: i32,
            pub compositeCount: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState+BindingState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState/BindingState", feature = "UnityEngine+InputSystem+InputActionState+BindingState")]
    struct InputActionState_BindingState, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<32, u64>,
        }
        accessors {
            safe fn m_ControlCount, set_m_ControlCount: u8 = 0x0;
            safe fn m_InteractionCount, set_m_InteractionCount: u8 = 0x1;
            safe fn m_ProcessorCount, set_m_ProcessorCount: u8 = 0x2;
            safe fn m_MapIndex, set_m_MapIndex: u8 = 0x3;
            safe fn m_Flags, set_m_Flags: u8 = 0x4;
            safe fn m_PartIndex, set_m_PartIndex: u8 = 0x5;
            safe fn m_ActionIndex, set_m_ActionIndex: u16 = 0x6;
            safe fn m_CompositeOrCompositeBindingIndex, set_m_CompositeOrCompositeBindingIndex: u16 = 0x8;
            safe fn m_ProcessorStartIndex, set_m_ProcessorStartIndex: u16 = 0xa;
            safe fn m_InteractionStartIndex, set_m_InteractionStartIndex: u16 = 0xc;
            safe fn m_ControlStartIndex, set_m_ControlStartIndex: u16 = 0xe;
            safe fn m_PressTime, set_m_PressTime: f64 = 0x10;
            safe fn m_TriggerEventIdForComposite, set_m_TriggerEventIdForComposite: i32 = 0x18;
            safe fn __padding, set___padding: i32 = 0x1c;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputActionState+BindingState+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::InputActionState_BindingState_Flags;
        }
        methods {
            inst fn get_actionIndex() -> i32;
            inst fn get_chainsWithNext() -> bool;
            inst fn get_compositeOrCompositeBindingIndex() -> i32;
            inst fn get_controlCount() -> i32;
            inst fn get_controlStartIndex() -> i32;
            inst fn get_flags() -> crate::UnityEngine::InputSystem::InputActionState_BindingState_Flags;
            inst fn get_initialStateCheckPending() -> bool;
            inst fn get_interactionCount() -> i32;
            inst fn get_interactionStartIndex() -> i32;
            inst fn get_isComposite() -> bool;
            inst fn get_isEndOfChain() -> bool;
            inst fn get_isPartOfChain() -> bool;
            inst fn get_isPartOfComposite() -> bool;
            inst fn get_mapIndex() -> i32;
            inst fn get_partIndex() -> i32;
            inst fn get_pressTime() -> f64;
            inst fn get_processorCount() -> i32;
            inst fn get_processorStartIndex() -> i32;
            inst fn get_triggerEventIdForComposite() -> i32;
            inst fn get_wantsInitialStateCheck() -> bool;
            inst fn set_actionIndex(value: i32);
            inst fn set_chainsWithNext(value: bool);
            inst fn set_compositeOrCompositeBindingIndex(value: i32);
            inst fn set_controlCount(value: i32);
            inst fn set_controlStartIndex(value: i32);
            inst fn set_flags(value: crate::UnityEngine::InputSystem::InputActionState_BindingState_Flags);
            inst fn set_initialStateCheckPending(value: bool);
            inst fn set_interactionCount(value: i32);
            inst fn set_interactionStartIndex(value: i32);
            inst fn set_isComposite(value: bool);
            inst fn set_isEndOfChain(value: bool);
            inst fn set_isPartOfComposite(value: bool);
            inst fn set_mapIndex(value: i32);
            inst fn set_partIndex(value: i32);
            inst fn set_pressTime(value: f64);
            inst fn set_processorCount(value: i32);
            inst fn set_processorStartIndex(value: i32);
            inst fn set_triggerEventIdForComposite(value: i32);
            inst fn set_wantsInitialStateCheck(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState+BindingState+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState/BindingState/Flags")]
    enum InputActionState_BindingState_Flags: i32 {
        ChainsWithNext = 1i32,
        EndOfChain = 2i32,
        Composite = 4i32,
        PartOfComposite = 8i32,
        InitialStateCheckPending = 16i32,
        WantsInitialStateCheck = 32i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState+GlobalState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState/GlobalState", feature = "UnityEngine+InputSystem+InputActionState+GlobalState")]
    struct InputActionState_GlobalState {
        fields {
            pub globalList: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::System::Runtime::InteropServices::GCHandle>,
            pub onActionChange: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, crate::UnityEngine::InputSystem::InputActionChange>>>,
            pub onActionControlsChanged: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState+InteractionState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState/InteractionState", feature = "UnityEngine+InputSystem+InputActionState+InteractionState")]
    struct InputActionState_InteractionState, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<48, u64>,
        }
        accessors {
            safe fn m_TriggerControlIndex, set_m_TriggerControlIndex: u16 = 0x0;
            safe fn m_Phase, set_m_Phase: u8 = 0x2;
            safe fn m_Flags, set_m_Flags: u8 = 0x3;
            safe fn m_TimerDuration, set_m_TimerDuration: f32 = 0x4;
            safe fn m_StartTime, set_m_StartTime: f64 = 0x8;
            safe fn m_TimerStartTime, set_m_TimerStartTime: f64 = 0x10;
            safe fn m_PerformedTime, set_m_PerformedTime: f64 = 0x18;
            safe fn m_TotalTimeoutCompletionTimeDone, set_m_TotalTimeoutCompletionTimeDone: f32 = 0x20;
            safe fn m_TotalTimeoutCompletionTimeRemaining, set_m_TotalTimeoutCompletionTimeRemaining: f32 = 0x24;
            safe fn m_TimerMonitorIndex, set_m_TimerMonitorIndex: i64 = 0x28;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputActionState+InteractionState+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::InputActionState_InteractionState_Flags;
        }
        methods {
            inst fn get_isTimerRunning() -> bool;
            inst fn get_performedTime() -> f64;
            inst fn get_phase() -> crate::UnityEngine::InputSystem::InputActionPhase;
            inst fn get_startTime() -> f64;
            inst fn get_timerDuration() -> f32;
            inst fn get_timerMonitorIndex() -> i64;
            inst fn get_timerStartTime() -> f64;
            inst fn get_totalTimeoutCompletionDone() -> f32;
            inst fn get_totalTimeoutCompletionTimeRemaining() -> f32;
            inst fn get_triggerControlIndex() -> i32;
            inst fn set_isTimerRunning(value: bool);
            inst fn set_performedTime(value: f64);
            inst fn set_phase(value: crate::UnityEngine::InputSystem::InputActionPhase);
            inst fn set_startTime(value: f64);
            inst fn set_timerDuration(value: f32);
            inst fn set_timerMonitorIndex(value: i64);
            inst fn set_timerStartTime(value: f64);
            inst fn set_totalTimeoutCompletionDone(value: f32);
            inst fn set_totalTimeoutCompletionTimeRemaining(value: f32);
            inst fn set_triggerControlIndex(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState+InteractionState+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState/InteractionState/Flags")]
    enum InputActionState_InteractionState_Flags: i32 {
        TimerRunning = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState+TriggerState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState/TriggerState", feature = "UnityEngine+InputSystem+InputActionState+TriggerState")]
    struct InputActionState_TriggerState, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<68, u64>,
        }
        accessors {
            safe fn m_Phase, set_m_Phase: u8 = 0x0;
            safe fn m_Flags, set_m_Flags: u8 = 0x1;
            safe fn m_MapIndex, set_m_MapIndex: u8 = 0x2;
            safe fn m_ControlIndex, set_m_ControlIndex: u16 = 0x4;
            safe fn m_Time, set_m_Time: f64 = 0x8;
            safe fn m_StartTime, set_m_StartTime: f64 = 0x10;
            safe fn m_BindingIndex, set_m_BindingIndex: u16 = 0x18;
            safe fn m_InteractionIndex, set_m_InteractionIndex: u16 = 0x1a;
            safe fn m_Magnitude, set_m_Magnitude: f32 = 0x1c;
            safe fn m_LastPerformedInUpdate, set_m_LastPerformedInUpdate: u32 = 0x20;
            safe fn m_LastCanceledInUpdate, set_m_LastCanceledInUpdate: u32 = 0x24;
            safe fn m_PressedInUpdate, set_m_PressedInUpdate: u32 = 0x28;
            safe fn m_ReleasedInUpdate, set_m_ReleasedInUpdate: u32 = 0x2c;
            safe fn m_LastCompletedInUpdate, set_m_LastCompletedInUpdate: u32 = 0x30;
            safe fn framePerformed, set_framePerformed: i32 = 0x34;
            safe fn framePressed, set_framePressed: i32 = 0x38;
            safe fn frameReleased, set_frameReleased: i32 = 0x3c;
            safe fn frameCompleted, set_frameCompleted: i32 = 0x40;
        }
        consts {
            kMaxNumBindings: i32 = 65535i32;
            kMaxNumControls: i32 = 65535i32;
            kMaxNumMaps: i32 = 255i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputActionState+TriggerState+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::InputActionState_TriggerState_Flags;
        }
        methods {
            inst fn get_bindingIndex() -> i32;
            inst fn get_controlIndex() -> i32;
            inst fn get_flags() -> crate::UnityEngine::InputSystem::InputActionState_TriggerState_Flags;
            inst fn get_hasMultipleConcurrentActuations() -> bool;
            inst fn get_haveMagnitude() -> bool;
            inst fn get_inProcessing() -> bool;
            inst fn get_interactionIndex() -> i32;
            inst fn get_isButton() -> bool;
            inst fn get_isCanceled() -> bool;
            inst fn get_isDisabled() -> bool;
            inst fn get_isPassThrough() -> bool;
            inst fn get_isPerformed() -> bool;
            inst fn get_isPressed() -> bool;
            inst fn get_isStarted() -> bool;
            inst fn get_isWaiting() -> bool;
            inst fn get_lastCanceledInUpdate() -> u32;
            inst fn get_lastCompletedInUpdate() -> u32;
            inst fn get_lastPerformedInUpdate() -> u32;
            inst fn get_magnitude() -> f32;
            inst fn get_mapIndex() -> i32;
            inst fn get_mayNeedConflictResolution() -> bool;
            inst fn get_phase() -> crate::UnityEngine::InputSystem::InputActionPhase;
            inst fn get_pressedInUpdate() -> u32;
            inst fn get_releasedInUpdate() -> u32;
            inst fn get_startTime() -> f64;
            inst fn get_time() -> f64;
            inst fn set_bindingIndex(value: i32);
            inst fn set_controlIndex(value: i32);
            inst fn set_flags(value: crate::UnityEngine::InputSystem::InputActionState_TriggerState_Flags);
            inst fn set_hasMultipleConcurrentActuations(value: bool);
            inst fn set_inProcessing(value: bool);
            inst fn set_interactionIndex(value: i32);
            inst fn set_isButton(value: bool);
            inst fn set_isPassThrough(value: bool);
            inst fn set_isPressed(value: bool);
            inst fn set_lastCanceledInUpdate(value: u32);
            inst fn set_lastCompletedInUpdate(value: u32);
            inst fn set_lastPerformedInUpdate(value: u32);
            inst fn set_magnitude(value: f32);
            inst fn set_mapIndex(value: i32);
            inst fn set_mayNeedConflictResolution(value: bool);
            inst fn set_phase(value: crate::UnityEngine::InputSystem::InputActionPhase);
            inst fn set_pressedInUpdate(value: u32);
            inst fn set_releasedInUpdate(value: u32);
            inst fn set_startTime(value: f64);
            inst fn set_time(value: f64);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState+TriggerState+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState/TriggerState/Flags")]
    enum InputActionState_TriggerState_Flags: i32 {
        HaveMagnitude = 1i32,
        PassThrough = 2i32,
        MayNeedConflictResolution = 4i32,
        HasMultipleConcurrentActuations = 8i32,
        InProcessing = 16i32,
        Button = 32i32,
        Pressed = 64i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionState+UnmanagedMemory")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionState/UnmanagedMemory", feature = "UnityEngine+InputSystem+InputActionState+UnmanagedMemory")]
    struct InputActionState_UnmanagedMemory {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub basePtr: __il::Gc<__il::Il2CppObject>,
            pub mapCount: i32,
            pub actionCount: i32,
            pub interactionCount: i32,
            pub bindingCount: i32,
            pub controlCount: i32,
            pub compositeCount: i32,
            pub actionStates: __il::Gc<__il::Il2CppObject>,
            pub bindingStates: __il::Gc<__il::Il2CppObject>,
            pub interactionStates: __il::Gc<__il::Il2CppObject>,
            pub controlMagnitudes: __il::Gc<__il::Il2CppObject>,
            pub compositeMagnitudes: __il::Gc<__il::Il2CppObject>,
            pub enabledControls: __il::Gc<__il::Il2CppObject>,
            pub actionBindingIndicesAndCounts: __il::Gc<__il::Il2CppObject>,
            pub actionBindingIndices: __il::Gc<__il::Il2CppObject>,
            pub controlIndexToBindingIndex: __il::Gc<__il::Il2CppObject>,
            pub controlGroupingAndComplexity: __il::Gc<__il::Il2CppObject>,
            pub controlGroupingInitialized: bool,
            pub mapIndices: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn AllocFromBlob(top: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, _cordl_size: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn Allocate(mapCount: i32, actionCount: i32, bindingCount: i32, controlCount: i32, interactionCount: i32, compositeCount: i32);
            inst fn Clone() -> crate::UnityEngine::InputSystem::InputActionState_UnmanagedMemory;
            inst fn CopyDataFrom(memory: crate::UnityEngine::InputSystem::InputActionState_UnmanagedMemory);
            inst fn Dispose();
            inst fn get_isAllocated() -> bool;
            inst fn get_sizeInBytes() -> i32;
        }
    }
}
