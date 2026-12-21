use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+CollectionWrapper_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "CollectionWrapper`1", feature = "Newtonsoft+Json+Utilities+CollectionWrapper_1")]
    class CollectionWrapper_1<T>: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Utilities::IWrappedCollection,
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::IList>,
            pub _genericCollection: __il::Gc<crate::System::Collections::Generic::ICollection_1<T>>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(29) fn Add(item: T);
            virtual(30) fn Clear();
            virtual(31) fn Contains(item: T) -> bool;
            virtual(32) fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            virtual(36) fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            static fn IsCompatibleObject(value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_ICollection_1_1(list: __il::Gc<crate::System::Collections::Generic::ICollection_1<T>>);
            ctor fn New_IList0(list: __il::Gc<crate::System::Collections::IList>);
            virtual(35) fn Remove(item: T) -> bool;
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Collections_IList_Add(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.Add";
            inst fn System_Collections_IList_Contains(value: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IList.Contains";
            inst fn System_Collections_IList_IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.IndexOf";
            inst fn System_Collections_IList_Insert(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Insert";
            inst fn System_Collections_IList_Remove(value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Remove";
            inst fn System_Collections_IList_RemoveAt(index: i32) = "System.Collections.IList.RemoveAt";
            inst fn System_Collections_IList_get_IsFixedSize() -> bool = "System.Collections.IList.get_IsFixedSize";
            inst fn System_Collections_IList_get_Item(index: i32) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IList.get_Item";
            inst fn System_Collections_IList_set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.set_Item";
            static fn VerifyValueType(value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_ICollection_1_1(list: __il::Gc<crate::System::Collections::Generic::ICollection_1<T>>) = ".ctor";
            inst fn _ctor_IList0(list: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            virtual(33) fn get_Count() -> i32;
            virtual(34) fn get_IsReadOnly() -> bool;
            inst fn get_UnderlyingCollection() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
