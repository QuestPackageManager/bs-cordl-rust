use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputDevice", feature = "UnityEngine+InputSystem+InputDevice")]
    class InputDevice: crate::UnityEngine::InputSystem::InputControl, fields_at = 0xdc {
        fields {
            pub m_DeviceFlags: crate::UnityEngine::InputSystem::InputDevice_DeviceFlags,
            pub m_DeviceId: i32,
            pub m_ParticipantId: i32,
            pub m_DeviceIndex: i32,
            pub m_CurrentProcessedEventBytesOnUpdate: u32,
            pub m_Description: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription,
            pub m_LastUpdateTimeInternal: f64,
            pub m_CurrentUpdateStepCount: u32,
            pub m_AliasesForEachControl: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Utilities::InternedString>>,
            pub m_UsagesForEachControl: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Utilities::InternedString>>,
            pub m_UsageToControl: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>,
            pub m_ChildrenForEachControl: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>,
            pub m_UpdatedButtons: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_ButtonControlsCheckingPressState: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>>>,
            pub m_UseCachePathForButtonPresses: bool,
            pub m_StateOffsetToControlMap: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_ControlTreeNodes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode>>,
            pub m_ControlTreeIndices: __il::Gc<__il::Il2CppArray<u16>>,
        }
        consts {
            InvalidDeviceId: i32 = 0i32;
            kControlIndexBits: i32 = 10i32;
            kInvalidDeviceIndex: i32 = -1i32;
            kLocalParticipantId: i32 = 0i32;
            kStateOffsetBits: i32 = 13i32;
            kStateSizeBits: i32 = 9i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputDevice+ControlBitRangeNode")]
            pub ControlBitRangeNode = crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode;
            #[cfg(feature = "UnityEngine+InputSystem+InputDevice+DeviceFlags")]
            pub DeviceFlags = crate::UnityEngine::InputSystem::InputDevice_DeviceFlags;
        }
        methods {
            inst fn AddDeviceUsage(usage: crate::UnityEngine::InputSystem::Utilities::InternedString);
            static fn Build<TDevice>(layoutName: __il::Gc<__il::Il2CppString>, layoutVariants: __il::Gc<__il::Il2CppString>, deviceDescription: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription, noPrecompiledLayouts: bool) -> TDevice;
            inst fn ClearDeviceUsages();
            virtual(12) fn CompareValue(firstStatePtr: __il::Gc<__il::Il2CppObject>, secondStatePtr: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn DecodeStateOffsetToControlMapEntry(entry: u32, controlIndex: __il::ByRefMut<u32>, stateOffset: __il::ByRefMut<u32>, stateSize: __il::ByRefMut<u32>);
            inst fn DumpControlBitRangeNode(nodeIndex: i32, node: crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode, startOffset: u32, sizeInBits: u32, output: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn DumpControlTree_1() -> __il::Gc<__il::Il2CppString> = "DumpControlTree";
            inst fn DumpControlTree_InputDevice_ControlBitRangeNode_u32_List_1_0(parentNode: crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode, startOffset: u32, output: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) = "DumpControlTree";
            static fn EncodeStateOffsetToControlMapEntry(controlIndex: u32, stateOffsetInBits: u32, stateSizeInBits: u32) -> u32;
            inst fn ExecuteCommand_ByRefMut0<TCommand>(command: __il::ByRefMut<TCommand>) -> i64 = "ExecuteCommand";
            virtual(21) fn ExecuteCommand_Il2CppObject1(commandPtr: __il::Gc<__il::Il2CppObject>) -> i64 = "ExecuteCommand";
            inst fn ExecuteDisableCommand() -> bool;
            inst fn ExecuteEnableCommand() -> bool;
            static fn HasDataChangedInRange(deviceStatePtr: __il::Gc<__il::Il2CppObject>, statePtr: __il::Gc<__il::Il2CppObject>, startOffset: u32, sizeInBits: u32) -> bool;
            virtual(17) fn MakeCurrent();
            ctor fn New();
            inst fn NotifyAdded();
            inst fn NotifyConfigurationChanged();
            inst fn NotifyRemoved();
            virtual(18) fn OnAdded();
            virtual(20) fn OnConfigurationChanged();
            virtual(19) fn OnRemoved();
            inst fn QueryEnabledStateFromRuntime() -> bool;
            virtual(7) fn ReadValueFromBufferAsObject(buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn ReadValueFromStateAsObject(statePtr: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(9) fn ReadValueFromStateIntoBuffer(statePtr: __il::Gc<__il::Il2CppObject>, bufferPtr: __il::Gc<__il::Il2CppObject>, bufferSize: i32);
            inst fn RemoveDeviceUsage(usage: crate::UnityEngine::InputSystem::Utilities::InternedString);
            inst fn RequestReset() -> bool;
            inst fn RequestSync() -> bool;
            inst fn WriteChangedControlStates(deviceStateBuffer: __il::Gc<__il::Il2CppObject>, statePtr: __il::Gc<__il::Il2CppObject>, stateSizeInBytes: u32, stateOffsetInDevice: u32);
            inst fn WriteChangedControlStatesInternal(statePtr: __il::Gc<__il::Il2CppObject>, deviceStatePtr: __il::Gc<__il::Il2CppObject>, parentNode: crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode, startOffset: u32);
            inst fn WritePartialChangedControlStatesInternal(stateSizeInBits: u32, stateOffsetInDeviceInBits: u32, parentNode: crate::UnityEngine::InputSystem::InputDevice_ControlBitRangeNode, startOffset: u32);
            inst fn _ctor() = ".ctor";
            inst fn get_added() -> bool;
            static fn get_all() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>;
            inst fn get_allControls() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>;
            inst fn get_canDeviceRunInBackground() -> bool;
            inst fn get_canRunInBackground() -> bool;
            inst fn get_description() -> crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription;
            inst fn get_deviceId() -> i32;
            inst fn get_disabledInFrontend() -> bool;
            inst fn get_disabledInRuntime() -> bool;
            inst fn get_disabledWhileInBackground() -> bool;
            inst fn get_enabled() -> bool;
            inst fn get_hasControlsWithDefaultState() -> bool;
            inst fn get_hasDontResetControls() -> bool;
            inst fn get_hasEventMerger() -> bool;
            inst fn get_hasEventPreProcessor() -> bool;
            inst fn get_hasStateCallbacks() -> bool;
            inst fn get_lastUpdateTime() -> f64;
            inst fn get_native() -> bool;
            inst fn get_remote() -> bool;
            inst fn get_updateBeforeRender() -> bool;
            virtual(5) fn get_valueSizeInBytes() -> i32;
            virtual(4) fn get_valueType() -> __il::Gc<crate::System::Type>;
            inst fn get_wasUpdatedThisFrame() -> bool;
            inst fn set_disabledInFrontend(value: bool);
            inst fn set_disabledInRuntime(value: bool);
            inst fn set_disabledWhileInBackground(value: bool);
            inst fn set_hasControlsWithDefaultState(value: bool);
            inst fn set_hasDontResetControls(value: bool);
            inst fn set_hasEventMerger(value: bool);
            inst fn set_hasEventPreProcessor(value: bool);
            inst fn set_hasStateCallbacks(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputDevice+ControlBitRangeNode")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputDevice/ControlBitRangeNode", feature = "UnityEngine+InputSystem+InputDevice+ControlBitRangeNode")]
    struct InputDevice_ControlBitRangeNode, packed = 1 {
        fields {
            pub endBitOffset: u16,
            pub leftChildIndex: i16,
            pub controlStartIndex: u16,
            pub controlCount: u8,
        }
        methods {
            inst fn _ctor(endOffset: u16) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputDevice+DeviceFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputDevice/DeviceFlags")]
    enum InputDevice_DeviceFlags: i32 {
        CanRunInBackground = 2048i32,
        CanRunInBackgroundHasBeenQueried = 4096i32,
        DisabledInFrontend = 32i32,
        DisabledInRuntime = 128i32,
        DisabledStateHasBeenQueriedFromRuntime = 64i32,
        DisabledWhileInBackground = 256i32,
        HasControlsWithDefaultState = 4i32,
        HasDontResetControls = 1024i32,
        HasEventMerger = 8192i32,
        HasEventPreProcessor = 16384i32,
        HasStateCallbacks = 2i32,
        Native = 16i32,
        Remote = 8i32,
        UpdateBeforeRender = 1i32,
    }
}
