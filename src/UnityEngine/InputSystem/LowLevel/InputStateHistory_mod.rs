use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateHistory")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateHistory", feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory")]
    class InputStateHistory: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor,
        }
        fields {
            pub _onRecordAdded_k__BackingField: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record>>,
            pub _onShouldRecordStateChange_k__BackingField: __il::Gc<crate::System::Func_4<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, f64, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, bool>>,
            pub m_Controls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>,
            pub m_ControlCount: i32,
            pub m_RecordBuffer: crate::Unity::Collections::NativeArray_1<u8>,
            pub m_StateSizeInBytes: i32,
            pub m_RecordCount: i32,
            pub m_HistoryDepth: i32,
            pub m_ExtraMemoryPerRecord: i32,
            pub m_HeadIndex: i32,
            pub m_CurrentVersion: u32,
            pub m_UpdateMask: crate::System::Nullable_1<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType>,
            pub m_AddNewControls: bool,
        }
        consts {
            kDefaultHistorySize: i32 = 128i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Enumerator;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+Record")]
            pub Record = crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+RecordHeader")]
            pub RecordHeader = crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_RecordHeader;
        }
        methods {
            inst fn AddRecord(record: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record) -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record;
            inst fn Allocate();
            inst fn AllocateRecord(index: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            inst fn Clear();
            inst fn Destroy();
            inst fn Dispose();
            virtual(1) fn Finalize();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record>>;
            inst fn GetRecord(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetRecordUnchecked(index: i32) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_IEnumerable_1_3(controls: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>);
            ctor fn New_Il2CppString1(path: __il::Gc<__il::Il2CppString>);
            ctor fn New_InputControl2(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>);
            ctor fn New_i32_0(maxStateSizeInBytes: i32);
            inst fn ReadValue<TValue>(data: __il::Gc<__il::Il2CppObject>) -> TValue;
            inst fn ReadValueAsObject(data: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn RecordIndexToUserIndex(index: i32) -> i32;
            inst fn RecordStateChange_Il2CppObject_f64_1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, statePtr: __il::Gc<__il::Il2CppObject>, _cordl_time: f64) -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record = "RecordStateChange";
            inst fn RecordStateChange_InputEventPtr0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record = "RecordStateChange";
            inst fn StartRecording();
            inst fn StopRecording();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateChangeMonitor_NotifyControlStateChanged(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, monitorIndex: i64) = "UnityEngine.InputSystem.LowLevel.IInputStateChangeMonitor.NotifyControlStateChanged";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateChangeMonitor_NotifyTimerExpired(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, monitorIndex: i64, timerIndex: i32) = "UnityEngine.InputSystem.LowLevel.IInputStateChangeMonitor.NotifyTimerExpired";
            inst fn UserIndexToRecordIndex(index: i32) -> i32;
            inst fn _ctor_IEnumerable_1_3(controls: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>) = ".ctor";
            inst fn _ctor_Il2CppString1(path: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_InputControl2(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) = ".ctor";
            inst fn _ctor_i32_0(maxStateSizeInBytes: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record;
            inst fn get_bytesPerRecord() -> i32;
            inst fn get_controls() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>;
            inst fn get_extraMemoryPerRecord() -> i32;
            inst fn get_historyDepth() -> i32;
            inst fn get_onRecordAdded() -> __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record>>;
            inst fn get_onShouldRecordStateChange() -> __il::Gc<crate::System::Func_4<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, f64, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, bool>>;
            inst fn get_updateMask() -> crate::UnityEngine::InputSystem::LowLevel::InputUpdateType;
            inst fn get_version() -> u32;
            inst fn set_Item(index: i32, value: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record);
            inst fn set_extraMemoryPerRecord(value: i32);
            inst fn set_historyDepth(value: i32);
            inst fn set_onRecordAdded(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record>>);
            inst fn set_onShouldRecordStateChange(value: __il::Gc<crate::System::Func_4<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, f64, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, bool>>);
            inst fn set_updateMask(value: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateHistory+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateHistory/Enumerator", feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+Enumerator")]
    struct InputStateHistory_Enumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_History: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory>,
            pub m_Index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(history: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory>) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateHistory+Record")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateHistory/Record", feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+Record")]
    struct InputStateHistory_Record {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record>,
        }
        fields {
            pub m_Owner: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory>,
            pub m_IndexPlusOne: i32,
            pub m_Version: u32,
        }
        methods {
            inst fn CheckValid();
            inst fn CopyFrom(record: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputStateHistory_Record0(other: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetUnsafeExtraMemoryPtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetUnsafeExtraMemoryPtrUnchecked() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetUnsafeMemoryPtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetUnsafeMemoryPtrUnchecked() -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadValue<TValue>() -> TValue;
            inst fn ReadValueAsObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(owner: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory>, index: i32, header: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_control() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_header() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_index() -> i32;
            inst fn get_next() -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record;
            inst fn get_owner() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory>;
            inst fn get_previous() -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record;
            inst fn get_recordIndex() -> i32;
            inst fn get_time() -> f64;
            inst fn get_valid() -> bool;
            inst fn get_version() -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateHistory+RecordHeader")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateHistory/RecordHeader", feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+RecordHeader")]
    struct InputStateHistory_RecordHeader, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<24, u64>,
        }
        accessors {
            safe fn _cordl_time, set__cordl_time: f64 = 0x0;
            safe fn version, set_version: u32 = 0x8;
            safe fn controlIndex, set_controlIndex: i32 = 0xc;
            unsafe fn m_StateWithoutControlIndex, set_m_StateWithoutControlIndex: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_RecordHeader__m_StateWithoutControlIndex_e__FixedBuffer = 0xc;
            safe fn m_StateWithControlIndex, set_m_StateWithControlIndex: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_RecordHeader__m_StateWithControlIndex_e__FixedBuffer = 0x10;
        }
        consts {
            kSizeWithControlIndex: i32 = 16i32;
            kSizeWithoutControlIndex: i32 = 12i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+RecordHeader+_m_StateWithControlIndex_e__FixedBuffer")]
            pub _m_StateWithControlIndex_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_RecordHeader__m_StateWithControlIndex_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+RecordHeader+_m_StateWithoutControlIndex_e__FixedBuffer")]
            pub _m_StateWithoutControlIndex_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_RecordHeader__m_StateWithoutControlIndex_e__FixedBuffer;
        }
        methods {
            inst fn get_statePtrWithControlIndex() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_statePtrWithoutControlIndex() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateHistory+RecordHeader+_m_StateWithControlIndex_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateHistory/RecordHeader/<m_StateWithControlIndex>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+RecordHeader+_m_StateWithControlIndex_e__FixedBuffer")]
    struct InputStateHistory_RecordHeader__m_StateWithControlIndex_e__FixedBuffer {
        fields {
            pub FixedElementField: u8,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateHistory+RecordHeader+_m_StateWithoutControlIndex_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateHistory/RecordHeader/<m_StateWithoutControlIndex>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory+RecordHeader+_m_StateWithoutControlIndex_e__FixedBuffer")]
    struct InputStateHistory_RecordHeader__m_StateWithoutControlIndex_e__FixedBuffer {
        fields {
            pub FixedElementField: u8,
        }
    }
}
