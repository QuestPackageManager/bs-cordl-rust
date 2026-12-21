use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+EventDescriptorCollection")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "EventDescriptorCollection", feature = "System+ComponentModel+EventDescriptorCollection")]
    class EventDescriptorCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub _events: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::EventDescriptor>>>,
            pub _namedSort: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _comparer: __il::Gc<crate::System::Collections::IComparer>,
            pub _eventsOwned: bool,
            pub _needSort: bool,
            pub _readOnly: bool,
            pub _Count_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "System+ComponentModel+EventDescriptorCollection+ArraySubsetEnumerator")]
            pub ArraySubsetEnumerator = crate::System::ComponentModel::EventDescriptorCollection_ArraySubsetEnumerator;
        }
        methods {
            inst fn Add(value: __il::Gc<crate::System::ComponentModel::EventDescriptor>) -> i32;
            inst fn Clear();
            inst fn Contains(value: __il::Gc<crate::System::ComponentModel::EventDescriptor>) -> bool;
            inst fn EnsureEventsOwned();
            inst fn EnsureSize(sizeNeeded: i32);
            virtual(22) fn Find(name: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::System::ComponentModel::EventDescriptor>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn IndexOf(value: __il::Gc<crate::System::ComponentModel::EventDescriptor>) -> i32;
            inst fn Insert(index: i32, value: __il::Gc<crate::System::ComponentModel::EventDescriptor>);
            inst fn InternalSort_IComparer1(sorter: __il::Gc<crate::System::Collections::IComparer>) = "InternalSort";
            inst fn InternalSort_Il2CppArray0(names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "InternalSort";
            ctor fn New_Il2CppArray0(events: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::EventDescriptor>>>);
            ctor fn New__cordl_bool1(events: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::EventDescriptor>>>, readOnly: bool);
            inst fn Remove(value: __il::Gc<crate::System::ComponentModel::EventDescriptor>);
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Collections_IList_Add(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.Add";
            inst fn System_Collections_IList_Clear() = "System.Collections.IList.Clear";
            inst fn System_Collections_IList_Contains(value: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IList.Contains";
            inst fn System_Collections_IList_IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.IndexOf";
            inst fn System_Collections_IList_Insert(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Insert";
            inst fn System_Collections_IList_Remove(value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Remove";
            inst fn System_Collections_IList_RemoveAt(index: i32) = "System.Collections.IList.RemoveAt";
            inst fn System_Collections_IList_get_IsFixedSize() -> bool = "System.Collections.IList.get_IsFixedSize";
            inst fn System_Collections_IList_get_IsReadOnly() -> bool = "System.Collections.IList.get_IsReadOnly";
            inst fn System_Collections_IList_get_Item(index: i32) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IList.get_Item";
            inst fn System_Collections_IList_set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.set_Item";
            inst fn _ctor_Il2CppArray0(events: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::EventDescriptor>>>) = ".ctor";
            inst fn _ctor__cordl_bool1(events: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::EventDescriptor>>>, readOnly: bool) = ".ctor";
            inst fn get_Count() -> i32;
            virtual(21) fn get_Item_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ComponentModel::EventDescriptor> = "get_Item";
            virtual(20) fn get_Item_i32_0(index: i32) -> __il::Gc<crate::System::ComponentModel::EventDescriptor> = "get_Item";
            inst fn set_Count(value: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+EventDescriptorCollection+ArraySubsetEnumerator"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel", "EventDescriptorCollection/ArraySubsetEnumerator", feature = "System+ComponentModel+EventDescriptorCollection+ArraySubsetEnumerator")]
    class EventDescriptorCollection_ArraySubsetEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _array: __il::Gc<crate::System::Array>,
            pub _total: i32,
            pub _current: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(array: __il::Gc<crate::System::Array>, count: i32);
            inst fn Reset();
            inst fn _ctor(array: __il::Gc<crate::System::Array>, count: i32) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
