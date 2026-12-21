use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Collections+IndexedSet_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UI.Collections", "IndexedSet`1", feature = "UnityEngine+UI+Collections+IndexedSet_1")]
    class IndexedSet_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IList_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_List: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub m_Dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<T, i32>>,
            pub m_EnabledObjectCount: i32,
        }
        methods {
            inst fn AddUnique(item: T, isActive: bool) -> bool;
            inst fn Add_T0(item: T) = "Add";
            inst fn Add__cordl_bool1(item: T, isActive: bool) = "Add";
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            inst fn DisableItem(item: T) -> bool;
            inst fn EnableItem(item: T) -> bool;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn IndexOf(item: T) -> i32;
            inst fn Insert(index: i32, item: T);
            ctor fn New();
            inst fn Remove(item: T) -> bool;
            inst fn RemoveAll(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>);
            inst fn RemoveAt(index: i32);
            inst fn Sort(sortLayoutFunction: __il::Gc<crate::System::Comparison_1<T>>);
            inst fn Swap(index1: i32, index2: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(index: i32) -> T;
            inst fn set_Item(index: i32, value: T);
        }
    }
}
