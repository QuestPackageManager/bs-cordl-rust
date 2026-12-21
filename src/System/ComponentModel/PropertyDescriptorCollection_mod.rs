use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+PropertyDescriptorCollection")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "PropertyDescriptorCollection", feature = "System+ComponentModel+PropertyDescriptorCollection")]
    class PropertyDescriptorCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub _cachedFoundProperties: __il::Gc<crate::System::Collections::IDictionary>,
            pub _cachedIgnoreCase: bool,
            pub _properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>,
            pub _namedSort: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _comparer: __il::Gc<crate::System::Collections::IComparer>,
            pub _propsOwned: bool,
            pub _needSort: bool,
            pub _readOnly: bool,
            pub _internalSyncObject: __il::Gc<__il::Il2CppObject>,
            pub _Count_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "System+ComponentModel+PropertyDescriptorCollection+PropertyDescriptorEnumerator")]
            pub PropertyDescriptorEnumerator = crate::System::ComponentModel::PropertyDescriptorCollection_PropertyDescriptorEnumerator;
        }
        methods {
            inst fn Add(value: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> i32;
            inst fn Clear();
            inst fn Contains(value: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> bool;
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn EnsurePropsOwned();
            inst fn EnsureSize(sizeNeeded: i32);
            virtual(33) fn Find(name: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor>;
            virtual(35) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn IndexOf(value: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> i32;
            inst fn Insert(index: i32, value: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>);
            inst fn InternalSort_IComparer1(sorter: __il::Gc<crate::System::Collections::IComparer>) = "InternalSort";
            inst fn InternalSort_Il2CppArray0(names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "InternalSort";
            ctor fn New_Il2CppArray0(properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>);
            ctor fn New__cordl_bool1(properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>, readOnly: bool);
            ctor fn New_i32_Il2CppArray_IComparer2(properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>, propCount: i32, namedSort: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, comparer: __il::Gc<crate::System::Collections::IComparer>);
            inst fn Remove(value: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>);
            inst fn RemoveAt(index: i32);
            virtual(34) fn Sort(names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IDictionary_Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IDictionary.Add";
            inst fn System_Collections_IDictionary_Clear() = "System.Collections.IDictionary.Clear";
            inst fn System_Collections_IDictionary_Contains(key: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IDictionary.Contains";
            inst fn System_Collections_IDictionary_GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator> = "System.Collections.IDictionary.GetEnumerator";
            inst fn System_Collections_IDictionary_Remove(key: __il::Gc<__il::Il2CppObject>) = "System.Collections.IDictionary.Remove";
            inst fn System_Collections_IDictionary_get_IsFixedSize() -> bool = "System.Collections.IDictionary.get_IsFixedSize";
            inst fn System_Collections_IDictionary_get_IsReadOnly() -> bool = "System.Collections.IDictionary.get_IsReadOnly";
            inst fn System_Collections_IDictionary_get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IDictionary.get_Item";
            inst fn System_Collections_IDictionary_get_Keys() -> __il::Gc<crate::System::Collections::ICollection> = "System.Collections.IDictionary.get_Keys";
            inst fn System_Collections_IDictionary_get_Values() -> __il::Gc<crate::System::Collections::ICollection> = "System.Collections.IDictionary.get_Values";
            inst fn System_Collections_IDictionary_set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IDictionary.set_Item";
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
            inst fn _ctor_Il2CppArray0(properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>) = ".ctor";
            inst fn _ctor__cordl_bool1(properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>, readOnly: bool) = ".ctor";
            inst fn _ctor_i32_Il2CppArray_IComparer2(properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>, propCount: i32, namedSort: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, comparer: __il::Gc<crate::System::Collections::IComparer>) = ".ctor";
            inst fn get_Count() -> i32;
            virtual(32) fn get_Item_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor> = "get_Item";
            virtual(31) fn get_Item_i32_0(index: i32) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor> = "get_Item";
            inst fn set_Count(value: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+PropertyDescriptorCollection+PropertyDescriptorEnumerator"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel", "PropertyDescriptorCollection/PropertyDescriptorEnumerator", feature = "System+ComponentModel+PropertyDescriptorCollection+PropertyDescriptorEnumerator")]
    class PropertyDescriptorCollection_PropertyDescriptorEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _owner: __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>,
            pub _index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(owner: __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>);
            inst fn Reset();
            inst fn _ctor(owner: __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
