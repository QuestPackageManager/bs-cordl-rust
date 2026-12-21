use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateHistory_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateHistory`1", feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory_1")]
    class InputStateHistory_1<TValue>: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>>,
            crate::System::Collections::Generic::IReadOnlyList_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>>,
            crate::System::Collections::IEnumerable,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory_1+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Enumerator<TValue>;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory_1+Record")]
            pub Record = crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>;
        }
        methods {
            inst fn AddRecord(record: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>) -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>;
            virtual(1) fn Finalize();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>>>;
            ctor fn New_Il2CppString2(path: __il::Gc<__il::Il2CppString>);
            ctor fn New_InputControl_1_1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>);
            ctor fn New_Nullable_1_0(maxStateSizeInBytes: crate::System::Nullable_1<i32>);
            inst fn RecordStateChange(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>, value: TValue, _cordl_time: f64) -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_Il2CppString2(path: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_InputControl_1_1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>) = ".ctor";
            inst fn _ctor_Nullable_1_0(maxStateSizeInBytes: crate::System::Nullable_1<i32>) = ".ctor";
            inst fn get_Item(index: i32) -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>;
            inst fn set_Item(index: i32, value: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateHistory_1+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateHistory`1/Enumerator", feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory_1+Enumerator")]
    struct InputStateHistory_1_Enumerator<TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_History: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<TValue>>,
            pub m_Index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(history: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<TValue>>) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateHistory_1+Record")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateHistory`1/Record", feature = "UnityEngine+InputSystem+LowLevel+InputStateHistory_1+Record")]
    struct InputStateHistory_1_Record<TValue> {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>>,
        }
        fields {
            pub m_Owner: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<TValue>>,
            pub m_IndexPlusOne: i32,
            pub m_Version: u32,
        }
        methods {
            inst fn CheckValid();
            inst fn CopyFrom(record: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputStateHistory_1_Record0(other: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetUnsafeExtraMemoryPtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetUnsafeExtraMemoryPtrUnchecked() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetUnsafeMemoryPtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetUnsafeMemoryPtrUnchecked() -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadValue() -> TValue;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppObject0(owner: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<TValue>>, index: i32, header: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_InputStateHistory_1_i32_1(owner: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<TValue>>, index: i32) = ".ctor";
            inst fn get_control() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl_1<TValue>>;
            inst fn get_header() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_index() -> i32;
            inst fn get_next() -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>;
            inst fn get_owner() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<TValue>>;
            inst fn get_previous() -> crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<TValue>;
            inst fn get_recordIndex() -> i32;
            inst fn get_time() -> f64;
            inst fn get_valid() -> bool;
        }
    }
}
