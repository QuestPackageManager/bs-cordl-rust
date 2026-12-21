use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ObservableList_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ObservableList`1", feature = "UnityEngine+Rendering+ObservableList_1")]
    class ObservableList_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IList_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_List: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub m_Comparison: __il::Gc<crate::System::Comparison_1<T>>,
            pub ItemAdded: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventHandler_1<T>>,
            pub ItemRemoved: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventHandler_1<T>>,
        }
        methods {
            inst fn Add_Il2CppArray1(items: __il::Gc<__il::Il2CppArray<T>>) = "Add";
            inst fn Add_T0(item: T) = "Add";
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn IndexOf(item: T) -> i32;
            inst fn Insert(index: i32, item: T);
            ctor fn New_0();
            ctor fn New_IEnumerable_1_Comparison_1_2(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, comparison: __il::Gc<crate::System::Comparison_1<T>>);
            ctor fn New_i32_Comparison_1_1(capacity: i32, comparison: __il::Gc<crate::System::Comparison_1<T>>);
            inst fn OnEvent(e: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventHandler_1<T>>, index: i32, item: T);
            inst fn RemoveAt(index: i32);
            inst fn Remove_Il2CppArray1(items: __il::Gc<__il::Il2CppArray<T>>) -> i32 = "Remove";
            inst fn Remove_T0(item: T) -> bool = "Remove";
            inst fn Sort();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEnumerable_1_Comparison_1_2(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, comparison: __il::Gc<crate::System::Comparison_1<T>>) = ".ctor";
            inst fn _ctor_i32_Comparison_1_1(capacity: i32, comparison: __il::Gc<crate::System::Comparison_1<T>>) = ".ctor";
            inst fn add_ItemAdded(value: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventHandler_1<T>>);
            inst fn add_ItemRemoved(value: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventHandler_1<T>>);
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(index: i32) -> T;
            inst fn remove_ItemAdded(value: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventHandler_1<T>>);
            inst fn remove_ItemRemoved(value: __il::Gc<crate::UnityEngine::Rendering::ListChangedEventHandler_1<T>>);
            inst fn set_Item(index: i32, value: T);
        }
    }
}
