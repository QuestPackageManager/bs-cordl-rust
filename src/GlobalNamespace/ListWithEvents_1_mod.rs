use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ListWithEvents_1")]
cordl_type! {
    #[il2cpp("", "ListWithEvents`1", feature = "ListWithEvents_1")]
    class ListWithEvents_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IList_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_List: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub OnElementAdded: __il::Gc<crate::System::Action_1<T>>,
            pub OnElementRemoved: __il::Gc<crate::System::Action_1<T>>,
        }
        methods {
            inst fn Add(item: T);
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn IndexOf(item: T) -> i32;
            inst fn Insert(index: i32, item: T);
            inst fn InvokeAdded(element: T);
            inst fn InvokeRemoved(element: T);
            ctor fn New();
            inst fn Remove(item: T) -> bool;
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn add_OnElementAdded(value: __il::Gc<crate::System::Action_1<T>>);
            inst fn add_OnElementRemoved(value: __il::Gc<crate::System::Action_1<T>>);
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(index: i32) -> T;
            inst fn remove_OnElementAdded(value: __il::Gc<crate::System::Action_1<T>>);
            inst fn remove_OnElementRemoved(value: __il::Gc<crate::System::Action_1<T>>);
            inst fn set_Item(index: i32, value: T);
        }
    }
}
