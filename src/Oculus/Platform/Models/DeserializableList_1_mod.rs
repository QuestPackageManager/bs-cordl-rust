use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+DeserializableList_1")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "DeserializableList`1", feature = "Oculus+Platform+Models+DeserializableList_1")]
    class DeserializableList_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IList_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _Data: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub _NextUrl: __il::Gc<__il::Il2CppString>,
            pub _PreviousUrl: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Add(item: T);
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn GetEnumerator1() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn IndexOf(obj: T) -> i32;
            inst fn Insert(index: i32, item: T);
            ctor fn New();
            inst fn Remove(item: T) -> bool;
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_Generic_ICollection_T__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<T>.get_IsReadOnly";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Data() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            inst fn get_HasNextPage() -> bool;
            inst fn get_HasPreviousPage() -> bool;
            inst fn get_Item(index: i32) -> T;
            inst fn get_NextUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PreviousUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Item(index: i32, value: T);
        }
    }
}
