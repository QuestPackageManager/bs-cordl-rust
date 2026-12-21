use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlList_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlList`1", feature = "UnityEngine+InputSystem+InputControlList_1")]
    struct InputControlList_1<TControl> {
        implements {
            crate::System::Collections::Generic::ICollection_1<TControl>,
            crate::System::Collections::Generic::IEnumerable_1<TControl>,
            crate::System::Collections::Generic::IList_1<TControl>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<TControl>,
            crate::System::Collections::Generic::IReadOnlyList_1<TControl>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        fields {
            pub m_Count: i32,
            pub m_Indices: crate::Unity::Collections::NativeArray_1<u64>,
            pub m_Allocator: crate::Unity::Collections::Allocator,
        }
        consts {
            kInvalidIndex: u64 = 18446744073709551615u64;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputControlList_1+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::InputControlList_1_Enumerator<TControl>;
        }
        methods {
            inst fn Add(item: TControl);
            inst fn AddRange(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TControl>>, count: i32, destinationIndex: i32);
            inst fn AddSlice<TList>(list: TList, count: i32, destinationIndex: i32, sourceIndex: i32);
            inst fn AppendTo(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TControl>>>, count: __il::ByRefMut<i32>);
            inst fn Clear();
            inst fn Contains_TControl0(item: TControl) -> bool = "Contains";
            inst fn Contains_i32_i32_1(item: TControl, startIndex: i32, count: i32) -> bool = "Contains";
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<TControl>>, arrayIndex: i32);
            inst fn Dispose();
            static fn FromIndex(index: u64) -> TControl;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TControl>>;
            inst fn IndexOf_TControl0(item: TControl) -> i32 = "IndexOf";
            inst fn IndexOf_i32_i32_1(item: TControl, startIndex: i32, count: i32) -> i32 = "IndexOf";
            inst fn Insert(index: i32, item: TControl);
            inst fn Remove(item: TControl) -> bool;
            inst fn RemoveAt(index: i32);
            inst fn Resize(_cordl_size: i32);
            inst fn Sort<TCompare>(startIndex: i32, count: i32, comparer: TCompare);
            inst fn SwapElements(index1: i32, index2: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray(dispose: bool) -> __il::Gc<__il::Il2CppArray<TControl>>;
            static fn ToIndex(control: TControl) -> u64;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Allocator_i32_0(allocator: crate::Unity::Collections::Allocator, initialCapacity: i32) = ".ctor";
            inst fn _ctor_IEnumerable_1_Allocator1(values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TControl>>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_Il2CppArray2(values: __il::Gc<__il::Il2CppArray<TControl>>) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(index: i32) -> TControl;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: TControl);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlList_1+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlList`1/Enumerator", feature = "UnityEngine+InputSystem+InputControlList_1+Enumerator")]
    struct InputControlList_1_Enumerator<TControl> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TControl>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Indices: __il::Gc<__il::Il2CppObject>,
            pub m_Count: i32,
            pub m_Current: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(list: crate::UnityEngine::InputSystem::InputControlList_1<TControl>) = ".ctor";
            inst fn get_Current() -> TControl;
        }
    }
}
