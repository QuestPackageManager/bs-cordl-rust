use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventStream")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventStream", feature = "UnityEngine+InputSystem+LowLevel+InputEventStream")]
    struct InputEventStream {
        fields {
            pub m_NativeBuffer: crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer,
            pub m_CurrentNativeEventReadPtr: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentNativeEventWritePtr: __il::Gc<__il::Il2CppObject>,
            pub m_RemainingNativeEventCount: i32,
            pub m_MaxAppendedEvents: i32,
            pub m_AppendBuffer: crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer,
            pub m_CurrentAppendEventReadPtr: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentAppendEventWritePtr: __il::Gc<__il::Il2CppObject>,
            pub m_RemainingAppendEventCount: i32,
            pub m_NumEventsRetainedInBuffer: i32,
            pub m_IsOpen: bool,
        }
        methods {
            inst fn Advance(leaveEventInBuffer: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn CleanUpAfterException();
            inst fn Close(eventBuffer: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer>);
            inst fn Peek() -> __il::Gc<__il::Il2CppObject>;
            inst fn Write(eventPtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(eventBuffer: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer>, maxAppendedEvents: i32) = ".ctor";
            inst fn get_currentEventPtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_isOpen() -> bool;
            inst fn get_numBytesRetainedInBuffer() -> u32;
            inst fn get_numEventsRetainedInBuffer() -> i32;
            inst fn get_remainingEventCount() -> i32;
        }
    }
}
