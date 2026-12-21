use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventBuffer", feature = "UnityEngine+InputSystem+LowLevel+InputEventBuffer")]
    struct InputEventBuffer {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
            crate::System::Collections::IEnumerable,
            crate::System::ICloneable,
            crate::System::IDisposable,
        }
        fields {
            pub m_Buffer: crate::Unity::Collections::NativeArray_1<u8>,
            pub m_SizeInBytes: i64,
            pub m_EventCount: i32,
            pub m_WeOwnTheBuffer: bool,
        }
        consts {
            BufferSizeUnknown: i64 = -1i64;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputEventBuffer+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer_Enumerator;
        }
        methods {
            inst fn AdvanceToNextEvent(currentReadPos: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, currentWritePos: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, numEventsRetainedInBuffer: __il::ByRefMut<i32>, numRemainingEvents: __il::ByRefMut<i32>, leaveEventInBuffer: bool);
            inst fn AllocateEvent(sizeInBytes: i32, capacityIncrementInBytes: i32, allocator: crate::Unity::Collections::Allocator) -> __il::Gc<__il::Il2CppObject>;
            inst fn AppendEvent(eventPtr: __il::Gc<__il::Il2CppObject>, capacityIncrementInBytes: i32, allocator: crate::Unity::Collections::Allocator);
            inst fn Clone() -> crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer;
            inst fn Contains(eventPtr: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn Dispose();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>;
            inst fn Reset();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            inst fn _ctor_Il2CppObject_i32_0(eventPtr: __il::Gc<__il::Il2CppObject>, eventCount: i32, sizeInBytes: i32, capacityInBytes: i32) = ".ctor";
            inst fn _ctor_NativeArray_1__cordl_bool1(buffer: crate::Unity::Collections::NativeArray_1<u8>, eventCount: i32, sizeInBytes: i32, transferNativeArrayOwnership: bool) = ".ctor";
            inst fn get_bufferPtr() -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr;
            inst fn get_capacityInBytes() -> i64;
            inst fn get_data() -> crate::Unity::Collections::NativeArray_1<u8>;
            inst fn get_eventCount() -> i32;
            inst fn get_sizeInBytes() -> i64;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventBuffer+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventBuffer/Enumerator", feature = "UnityEngine+InputSystem+LowLevel+InputEventBuffer+Enumerator")]
    struct InputEventBuffer_Enumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_EventCount: i32,
            pub m_CurrentEvent: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentIndex: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(buffer: crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr;
        }
    }
}
