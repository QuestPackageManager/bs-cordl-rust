use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+ReadOnlyArray_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "ReadOnlyArray`1", feature = "UnityEngine+InputSystem+Utilities+ReadOnlyArray_1")]
    struct ReadOnlyArray_1<TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TValue>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<TValue>,
            crate::System::Collections::Generic::IReadOnlyList_1<TValue>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Array: __il::Gc<__il::Il2CppArray<TValue>>,
            pub m_StartIndex: i32,
            pub m_Length: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+ReadOnlyArray_1+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1_Enumerator<TValue>;
        }
        methods {
            inst fn GetEnumerator() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1_Enumerator<TValue>;
            inst fn IndexOf(predicate: __il::Gc<crate::System::Predicate_1<TValue>>) -> i32;
            inst fn System_Collections_Generic_IEnumerable_TValue__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TValue>> = "System.Collections.Generic.IEnumerable<TValue>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<TValue>>;
            inst fn _ctor_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<TValue>>) = ".ctor";
            inst fn _ctor_i32_i32_1(array: __il::Gc<__il::Il2CppArray<TValue>>, index: i32, length: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> TValue;
            static fn op_Implicit(array: __il::Gc<__il::Il2CppArray<TValue>>) -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<TValue>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+ReadOnlyArray_1+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "ReadOnlyArray`1/Enumerator", feature = "UnityEngine+InputSystem+Utilities+ReadOnlyArray_1+Enumerator")]
    struct ReadOnlyArray_1_Enumerator<TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TValue>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Array: __il::Gc<__il::Il2CppArray<TValue>>,
            pub m_IndexStart: i32,
            pub m_IndexEnd: i32,
            pub m_Index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(array: __il::Gc<__il::Il2CppArray<TValue>>, index: i32, length: i32) = ".ctor";
            inst fn get_Current() -> TValue;
        }
    }
}
