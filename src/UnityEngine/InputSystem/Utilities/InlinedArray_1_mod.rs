use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+InlinedArray_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "InlinedArray`1", feature = "UnityEngine+InputSystem+Utilities+InlinedArray_1")]
    struct InlinedArray_1<TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TValue>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub length: i32,
            pub firstValue: TValue,
            pub additionalValues: __il::Gc<__il::Il2CppArray<TValue>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+InlinedArray_1+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::Utilities::InlinedArray_1_Enumerator<TValue>;
        }
        methods {
            inst fn AppendWithCapacity(value: TValue, capacityIncrement: i32) -> i32;
            inst fn Append_IEnumerable_1_1(values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>) = "Append";
            inst fn Append_TValue0(value: TValue) -> i32 = "Append";
            inst fn AssignWithCapacity(values: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TValue>);
            inst fn Clear();
            inst fn ClearWithCapacity();
            inst fn Clone() -> crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TValue>;
            inst fn Contains(value: TValue, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TValue>>) -> bool;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TValue>>;
            inst fn IndexOf(value: TValue) -> i32;
            inst fn Merge(other: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TValue>);
            inst fn Remove(value: TValue);
            inst fn RemoveAt(index: i32);
            inst fn RemoveAtByMovingTailWithCapacity(index: i32);
            inst fn RemoveAtWithCapacity(index: i32);
            inst fn RemoveByMovingTailWithCapacity(value: TValue) -> bool;
            inst fn SetLength(_cordl_size: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray_0() -> __il::Gc<__il::Il2CppArray<TValue>> = "ToArray";
            inst fn ToArray_Func_2_1<TOther>(mapFunction: __il::Gc<crate::System::Func_2<TValue, TOther>>) -> __il::Gc<__il::Il2CppArray<TOther>> = "ToArray";
            inst fn _ctor_IEnumerable_1_2(values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>) = ".ctor";
            inst fn _ctor_TValue0(value: TValue) = ".ctor";
            inst fn _ctor_TValue_Il2CppArray1(firstValue: TValue, additionalValues: __il::Gc<__il::Il2CppArray<TValue>>) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Item(index: i32) -> TValue;
            inst fn set_Item(index: i32, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+InlinedArray_1+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "InlinedArray`1/Enumerator", feature = "UnityEngine+InputSystem+Utilities+InlinedArray_1+Enumerator")]
    struct InlinedArray_1_Enumerator<TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TValue>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub array: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TValue>,
            pub index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn get_Current() -> TValue;
        }
    }
}
