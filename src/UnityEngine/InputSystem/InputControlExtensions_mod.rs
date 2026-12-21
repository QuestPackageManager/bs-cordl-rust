use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlExtensions", feature = "UnityEngine+InputSystem+InputControlExtensions")]
    class InputControlExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputControlExtensions+ControlBuilder")]
            pub ControlBuilder = crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlExtensions+DeviceBuilder")]
            pub DeviceBuilder = crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlExtensions+Enumerate")]
            pub Enumerate = crate::UnityEngine::InputSystem::InputControlExtensions_Enumerate;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlExtensions+InputEventControlCollection")]
            pub InputEventControlCollection = crate::UnityEngine::InputSystem::InputControlExtensions_InputEventControlCollection;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlExtensions+InputEventControlEnumerator")]
            pub InputEventControlEnumerator = crate::UnityEngine::InputSystem::InputControlExtensions_InputEventControlEnumerator;
        }
        methods {
            static fn AccumulateValueInEvent_InputControl_1_Il2CppObject_InputEventPtr0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<f32>>, currentStatePtr: __il::Gc<__il::Il2CppObject>, newState: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "AccumulateValueInEvent";
            static fn AccumulateValueInEvent_InputControl_1_Il2CppObject_InputEventPtr1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<crate::UnityEngine::Vector2>>, currentStatePtr: __il::Gc<__il::Il2CppObject>, newState: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "AccumulateValueInEvent";
            static fn BuildPath(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, deviceLayout: __il::Gc<__il::Il2CppString>, builder: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<__il::Il2CppString>;
            static fn CheckStateIsAtDefaultIgnoringNoise_Il2CppObject1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, statePtr: __il::Gc<__il::Il2CppObject>) -> bool = "CheckStateIsAtDefaultIgnoringNoise";
            static fn CheckStateIsAtDefaultIgnoringNoise_InputControl0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> bool = "CheckStateIsAtDefaultIgnoringNoise";
            static fn CheckStateIsAtDefault_Il2CppObject_Il2CppObject1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, statePtr: __il::Gc<__il::Il2CppObject>, maskPtr: __il::Gc<__il::Il2CppObject>) -> bool = "CheckStateIsAtDefault";
            static fn CheckStateIsAtDefault_InputControl0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> bool = "CheckStateIsAtDefault";
            static fn CompareStateIgnoringNoise(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, statePtr: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn CompareState_Il2CppObject0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, firstStatePtr: __il::Gc<__il::Il2CppObject>, secondStatePtr: __il::Gc<__il::Il2CppObject>, maskPtr: __il::Gc<__il::Il2CppObject>) -> bool = "CompareState";
            static fn CompareState_InputControl_Il2CppObject_Il2CppObject1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, statePtr: __il::Gc<__il::Il2CppObject>, maskPtr: __il::Gc<__il::Il2CppObject>) -> bool = "CompareState";
            static fn CopyState_ByRefMut1<TState>(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, state: __il::ByRefMut<TState>) = "CopyState";
            static fn CopyState_Il2CppObject_i32_0(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, buffer: __il::Gc<__il::Il2CppObject>, bufferSizeInBytes: i32) = "CopyState";
            static fn EnumerateChangedControls(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, magnitudeThreshold: f32) -> crate::UnityEngine::InputSystem::InputControlExtensions_InputEventControlCollection;
            static fn EnumerateControls(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, flags: crate::UnityEngine::InputSystem::InputControlExtensions_Enumerate, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, magnitudeThreshold: f32) -> crate::UnityEngine::InputSystem::InputControlExtensions_InputEventControlCollection;
            static fn FindControlsRecursive<TControl>(parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, controls: __il::Gc<crate::System::Collections::Generic::IList_1<TControl>>, predicate: __il::Gc<crate::System::Func_2<TControl, bool>>);
            static fn FindInParentChain<TControl>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> TControl;
            static fn GetAllButtonPresses(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, magnitude: f32, buttonControlsOnly: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>;
            static fn GetFirstButtonPressOrNull(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, magnitude: f32, buttonControlsOnly: bool) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            static fn GetStatePtrFromStateEvent(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> __il::Gc<__il::Il2CppObject>;
            static fn GetStatePtrFromStateEventUnchecked(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, eventType: crate::UnityEngine::InputSystem::Utilities::FourCC) -> __il::Gc<__il::Il2CppObject>;
            static fn HasButtonPress(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, magnitude: f32, buttonControlsOnly: bool) -> bool;
            static fn HasValueChangeInEvent(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
            static fn HasValueChangeInState(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, statePtr: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn IsActuated(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, threshold: f32) -> bool;
            static fn IsPressed(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, buttonPressPoint: f32) -> bool;
            static fn QueueValueChange<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, value: TValue, _cordl_time: f64);
            static fn ReadDefaultValueAsObject(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppObject>;
            static fn ReadUnprocessedValueFromEvent_ByRefMut1<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, inputEvent: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, value: __il::ByRefMut<TValue>) -> bool = "ReadUnprocessedValueFromEvent";
            static fn ReadUnprocessedValueFromEvent_InputControl_1_InputEventPtr0<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> TValue = "ReadUnprocessedValueFromEvent";
            static fn ReadValueAsObject(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppObject>;
            static fn ReadValueFromEventAsObject(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, inputEvent: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> __il::Gc<__il::Il2CppObject>;
            static fn ReadValueFromEvent_ByRefMut1<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, inputEvent: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, value: __il::ByRefMut<TValue>) -> bool = "ReadValueFromEvent";
            static fn ReadValueFromEvent_InputControl_1_InputEventPtr0<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, inputEvent: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> TValue = "ReadValueFromEvent";
            static fn ReadValueIntoBuffer(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32);
            static fn ResetToDefaultStateInEvent(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
            static fn Setup_InputControl0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder = "Setup";
            static fn Setup_InputDevice_i32_i32_i32_1(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, controlCount: i32, usageCount: i32, aliasCount: i32) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder = "Setup";
            static fn WriteValueFromObjectIntoEvent(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, value: __il::Gc<__il::Il2CppObject>);
            static fn WriteValueIntoEvent_InputControl0<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, value: TValue, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "WriteValueIntoEvent";
            static fn WriteValueIntoEvent_InputControl_1_1<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, value: TValue, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "WriteValueIntoEvent";
            static fn WriteValueIntoState_InputControl_1_Il2CppObject3<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, statePtr: __il::Gc<__il::Il2CppObject>) = "WriteValueIntoState";
            static fn WriteValueIntoState_InputControl_1_TValue_ByRefMut4<TValue, TState>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, value: TValue, state: __il::ByRefMut<TState>) = "WriteValueIntoState";
            static fn WriteValueIntoState_InputControl_1_TValue_Il2CppObject2<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, value: TValue, statePtr: __il::Gc<__il::Il2CppObject>) = "WriteValueIntoState";
            static fn WriteValueIntoState_InputControl_Il2CppObject0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, statePtr: __il::Gc<__il::Il2CppObject>) = "WriteValueIntoState";
            static fn WriteValueIntoState_InputControl_TValue_Il2CppObject1<TValue>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, value: TValue, statePtr: __il::Gc<__il::Il2CppObject>) = "WriteValueIntoState";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlExtensions+ControlBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlExtensions/ControlBuilder", feature = "UnityEngine+InputSystem+InputControlExtensions+ControlBuilder")]
    struct InputControlExtensions_ControlBuilder {
        fields {
            pub _control_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputControl>,
        }
        methods {
            inst fn At(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, index: i32) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn DontReset(value: bool) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn Finish();
            inst fn IsButton(value: bool) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn IsNoisy(value: bool) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn IsSynthetic(value: bool) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithAliases(startIndex: i32, count: i32) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithChildren(startIndex: i32, count: i32) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithDefaultState(value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithDisplayName(displayName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithLayout(layout: crate::UnityEngine::InputSystem::Utilities::InternedString) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithMinAndMax(min: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue, max: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithName(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithParent(parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithProcessor<TProcessor, TValue>(processor: TProcessor) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithShortDisplayName(shortDisplayName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithStateBlock(stateBlock: crate::UnityEngine::InputSystem::LowLevel::InputStateBlock) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn WithUsages(startIndex: i32, count: i32) -> crate::UnityEngine::InputSystem::InputControlExtensions_ControlBuilder;
            inst fn get_control() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn set_control(value: __il::Gc<crate::UnityEngine::InputSystem::InputControl>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlExtensions+DeviceBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlExtensions/DeviceBuilder", feature = "UnityEngine+InputSystem+InputControlExtensions+DeviceBuilder")]
    struct InputControlExtensions_DeviceBuilder {
        fields {
            pub _device_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
        }
        methods {
            inst fn Finish();
            inst fn IsNoisy(value: bool) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithChildren(startIndex: i32, count: i32) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithControlAlias(controlIndex: i32, alias: crate::UnityEngine::InputSystem::Utilities::InternedString) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithControlTree(controlTreeNodes: __il::Gc<__il::Il2CppArray<u8>>, controlTreeIndicies: __il::Gc<__il::Il2CppArray<u16>>) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithControlUsage(controlIndex: i32, usage: crate::UnityEngine::InputSystem::Utilities::InternedString, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithDisplayName(displayName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithLayout(layout: crate::UnityEngine::InputSystem::Utilities::InternedString) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithName(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithShortDisplayName(shortDisplayName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithStateBlock(stateBlock: crate::UnityEngine::InputSystem::LowLevel::InputStateBlock) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn WithStateOffsetToControlIndexMap(map: __il::Gc<__il::Il2CppArray<u32>>) -> crate::UnityEngine::InputSystem::InputControlExtensions_DeviceBuilder;
            inst fn get_device() -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn set_device(value: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlExtensions+Enumerate")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlExtensions/Enumerate")]
    enum InputControlExtensions_Enumerate: i32 {
        IgnoreControlsInCurrentState = 2i32,
        IgnoreControlsInDefaultState = 1i32,
        IncludeNoisyControls = 8i32,
        IncludeNonLeafControls = 16i32,
        IncludeSyntheticControls = 4i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputControlExtensions+InputEventControlCollection"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlExtensions/InputEventControlCollection", feature = "UnityEngine+InputSystem+InputControlExtensions+InputEventControlCollection")]
    struct InputControlExtensions_InputEventControlCollection {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
            pub m_EventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
            pub m_Flags: crate::UnityEngine::InputSystem::InputControlExtensions_Enumerate,
            pub m_MagnitudeThreshold: f32,
        }
        methods {
            inst fn GetEnumerator() -> crate::UnityEngine::InputSystem::InputControlExtensions_InputEventControlEnumerator;
            inst fn System_Collections_Generic_IEnumerable_UnityEngine_InputSystem_InputControl__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>> = "System.Collections.Generic.IEnumerable<UnityEngine.InputSystem.InputControl>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn get_eventPtr() -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputControlExtensions+InputEventControlEnumerator"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlExtensions/InputEventControlEnumerator", feature = "UnityEngine+InputSystem+InputControlExtensions+InputEventControlEnumerator")]
    struct InputControlExtensions_InputEventControlEnumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Flags: crate::UnityEngine::InputSystem::InputControlExtensions_Enumerate,
            pub m_Device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
            pub m_StateOffsetToControlIndex: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_StateOffsetToControlIndexLength: i32,
            pub m_AllControls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>,
            pub m_DefaultState: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentState: __il::Gc<__il::Il2CppObject>,
            pub m_NoiseMask: __il::Gc<__il::Il2CppObject>,
            pub m_EventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
            pub m_CurrentControl: __il::Gc<crate::UnityEngine::InputSystem::InputControl>,
            pub m_CurrentIndexInStateOffsetToControlIndexMap: i32,
            pub m_CurrentControlStateBitOffset: u32,
            pub m_EventState: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentBitOffset: u32,
            pub m_EndBitOffset: u32,
            pub m_MagnitudeThreshold: f32,
        }
        methods {
            inst fn CheckCurrent(numBits: u32) -> bool;
            inst fn CheckDefault(numBits: u32) -> bool;
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, flags: crate::UnityEngine::InputSystem::InputControlExtensions_Enumerate, magnitudeThreshold: f32) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
        }
    }
}
