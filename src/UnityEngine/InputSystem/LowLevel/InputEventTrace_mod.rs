use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventTrace")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventTrace", feature = "UnityEngine+InputSystem+LowLevel+InputEventTrace")]
    class InputEventTrace: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        fields {
            pub m_ChangeCounter: i32,
            pub m_Enabled: bool,
            pub m_OnFilterEvent: __il::Gc<crate::System::Func_3<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, bool>>,
            pub m_DeviceId: i32,
            pub m_EventListeners: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>>,
            pub m_EventBufferSize: i64,
            pub m_MaxEventBufferSize: i64,
            pub m_GrowIncrementSize: i64,
            pub m_EventCount: i64,
            pub m_EventSizeInBytes: i64,
            pub m_EventBufferStorage: u64,
            pub m_EventBufferHeadStorage: u64,
            pub m_EventBufferTailStorage: u64,
            pub m_HasWrapped: bool,
            pub m_RecordFrameMarkers: bool,
            pub m_DeviceInfos: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_DeviceInfo>>,
        }
        consts {
            kDefaultBufferSize: i32 = 1048576i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputEventTrace+DeviceInfo")]
            pub DeviceInfo = crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_DeviceInfo;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputEventTrace+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_Enumerator;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputEventTrace+FileFlags")]
            pub FileFlags = crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_FileFlags;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputEventTrace+ReplayController")]
            pub ReplayController = crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController;
        }
        methods {
            inst fn Allocate();
            inst fn Clear();
            inst fn Disable();
            inst fn Dispose();
            inst fn Enable();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>;
            inst fn GetNextEvent(current: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>) -> bool;
            static fn LoadFrom_Il2CppString0(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace> = "LoadFrom";
            static fn LoadFrom_Stream1(stream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace> = "LoadFrom";
            ctor fn New_InputDevice_i64__cordl_bool_i64_0(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, bufferSizeInBytes: i64, growBuffer: bool, maxBufferSizeInBytes: i64, growIncrementSizeInBytes: i64);
            ctor fn New_i64__cordl_bool_i64_1(bufferSizeInBytes: i64, growBuffer: bool, maxBufferSizeInBytes: i64, growIncrementSizeInBytes: i64);
            inst fn OnBeforeUpdate();
            inst fn OnInputEvent(inputEvent: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn ReadFrom_Il2CppString0(filePath: __il::Gc<__il::Il2CppString>) = "ReadFrom";
            inst fn ReadFrom_Stream1(stream: __il::Gc<crate::System::IO::Stream>) = "ReadFrom";
            inst fn Release();
            inst fn Replay() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController>;
            inst fn Resize(newBufferSize: i64, newMaxBufferSize: i64) -> bool;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn WriteTo_Il2CppString0(filePath: __il::Gc<__il::Il2CppString>) = "WriteTo";
            inst fn WriteTo_Stream1(stream: __il::Gc<crate::System::IO::Stream>) = "WriteTo";
            inst fn _ctor_InputDevice_i64__cordl_bool_i64_0(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, bufferSizeInBytes: i64, growBuffer: bool, maxBufferSizeInBytes: i64, growIncrementSizeInBytes: i64) = ".ctor";
            inst fn _ctor_i64__cordl_bool_i64_1(bufferSizeInBytes: i64, growBuffer: bool, maxBufferSizeInBytes: i64, growIncrementSizeInBytes: i64) = ".ctor";
            inst fn add_onEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>);
            static fn get_FrameMarkerEvent() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_allocatedSizeInBytes() -> i64;
            inst fn get_deviceId() -> i32;
            inst fn get_deviceInfos() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_DeviceInfo>;
            inst fn get_enabled() -> bool;
            inst fn get_eventCount() -> i64;
            static fn get_kFileFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_m_EventBuffer() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_m_EventBufferHead() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_m_EventBufferTail() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_maxSizeInBytes() -> i64;
            inst fn get_onFilterEvent() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, bool>>;
            inst fn get_recordFrameMarkers() -> bool;
            inst fn get_totalEventSizeInBytes() -> i64;
            inst fn remove_onEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>);
            inst fn set_deviceId(value: i32);
            inst fn set_m_EventBuffer(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_m_EventBufferHead(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_m_EventBufferTail(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_onFilterEvent(value: __il::Gc<crate::System::Func_3<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, bool>>);
            inst fn set_recordFrameMarkers(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventTrace+DeviceInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventTrace/DeviceInfo", feature = "UnityEngine+InputSystem+LowLevel+InputEventTrace+DeviceInfo")]
    struct InputEventTrace_DeviceInfo {
        fields {
            pub m_DeviceId: i32,
            pub m_Layout: __il::Gc<__il::Il2CppString>,
            pub m_StateFormat: crate::UnityEngine::InputSystem::Utilities::FourCC,
            pub m_StateSizeInBytes: i32,
            pub m_FullLayoutJson: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn get_deviceId() -> i32;
            inst fn get_layout() -> __il::Gc<__il::Il2CppString>;
            inst fn get_stateFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_stateSizeInBytes() -> i32;
            inst fn set_deviceId(value: i32);
            inst fn set_layout(value: __il::Gc<__il::Il2CppString>);
            inst fn set_stateFormat(value: crate::UnityEngine::InputSystem::Utilities::FourCC);
            inst fn set_stateSizeInBytes(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventTrace+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventTrace/Enumerator", feature = "UnityEngine+InputSystem+LowLevel+InputEventTrace+Enumerator")]
    class InputEventTrace_Enumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Trace: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace>,
            pub m_ChangeCounter: i32,
            pub m_Current: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(trace: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(trace: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace>) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventTrace+FileFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventTrace/FileFlags")]
    enum InputEventTrace_FileFlags: i32 {
        FixedUpdate = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventTrace+ReplayController")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventTrace/ReplayController", feature = "UnityEngine+InputSystem+LowLevel+InputEventTrace+ReplayController")]
    class InputEventTrace_ReplayController: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _finished_k__BackingField: bool,
            pub _paused_k__BackingField: bool,
            pub _position_k__BackingField: i32,
            pub m_EventTrace: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace>,
            pub m_Enumerator: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_Enumerator>,
            pub m_DeviceIDMappings: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::System::Collections::Generic::KeyValuePair_2<i32, i32>>,
            pub m_CreateNewDevices: bool,
            pub m_CreatedDevices: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>,
            pub m_OnFinished: __il::Gc<crate::System::Action>,
            pub m_OnEvent: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>,
            pub m_StartTimeAsPerFirstEvent: f64,
            pub m_StartTimeAsPerRuntime: f64,
            pub m_AllEventsByTimeIndex: i32,
            pub m_AllEventsByTime: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>,
        }
        methods {
            inst fn ApplyDeviceMapping(originalDeviceId: i32) -> i32;
            inst fn Dispose();
            inst fn Finished();
            inst fn MoveNext(skipFrameEvents: bool, eventPtr: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>) -> bool;
            ctor fn New(trace: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace>);
            inst fn OnBeginFrame();
            inst fn OnEvent(action: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>) -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController>;
            inst fn OnFinished(action: __il::Gc<crate::System::Action>) -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController>;
            inst fn PlayAllEvents() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController>;
            inst fn PlayAllEventsAccordingToTimestamps() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController>;
            inst fn PlayAllFramesOneByOne() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController>;
            inst fn PlayOneEvent() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController>;
            inst fn QueueEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn Rewind() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController>;
            inst fn WithAllDevicesMappedToNewInstances() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController>;
            inst fn WithDeviceMappedFromTo_InputDevice_InputDevice0(recordedDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, playbackDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController> = "WithDeviceMappedFromTo";
            inst fn WithDeviceMappedFromTo_i32_i32_1(recordedDeviceId: i32, playbackDeviceId: i32) -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace_ReplayController> = "WithDeviceMappedFromTo";
            inst fn _ctor(trace: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace>) = ".ctor";
            inst fn get_createdDevices() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>;
            inst fn get_finished() -> bool;
            inst fn get_paused() -> bool;
            inst fn get_position() -> i32;
            inst fn get_trace() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputEventTrace>;
            inst fn set_finished(value: bool);
            inst fn set_paused(value: bool);
            inst fn set_position(value: i32);
        }
    }
}
