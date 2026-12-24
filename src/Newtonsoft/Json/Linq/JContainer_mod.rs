use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JContainer")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JContainer", feature = "Newtonsoft+Json+Linq+JContainer")]
    class JContainer: crate::Newtonsoft::Json::Linq::JToken, contract = JContainer_Methods {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
            crate::System::Collections::Specialized::INotifyCollectionChanged,
            crate::System::ComponentModel::IBindingList,
            crate::System::ComponentModel::ITypedList,
        }
        fields {
            pub _listChanged: __il::Gc<crate::System::ComponentModel::ListChangedEventHandler>,
            pub _addingNew: __il::Gc<crate::System::ComponentModel::AddingNewEventHandler>,
            pub _collectionChanged: __il::Gc<crate::System::Collections::Specialized::NotifyCollectionChangedEventHandler>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
            pub _busy: bool,
        }
        methods {
            virtual(91) fn Add(content: __il::Gc<__il::Il2CppObject>);
            inst fn AddAndSkipParentCheck(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn AddFirst(content: __il::Gc<__il::Il2CppObject>);
            inst fn CheckReentrancy();
            virtual(22) fn Children() -> crate::Newtonsoft::Json::Linq::JEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>;
            virtual(86) fn ClearItems();
            virtual(88) fn ContainsItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            inst fn ContentsEqual(container: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>) -> bool;
            inst fn ContentsHashCode() -> i32;
            virtual(89) fn CopyItemsTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            virtual(76) fn CreateChildrenCollection() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            static fn CreateFromContent(content: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn CreateWriter() -> __il::Gc<crate::Newtonsoft::Json::JsonWriter>;
            inst fn Descendants() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn DescendantsAndSelf() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn EnsureParentToken(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, skipParentCheck: bool, copyAnnotations: bool) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn EnsureValue(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn GetDescendants(_cordl_self: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            virtual(84) fn GetItem(index: i32) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            abstract(80) fn IndexOfItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32;
            virtual(81) fn InsertItem(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, skipParentCheck: bool, copyAnnotations: bool) -> bool;
            inst fn IsMultiContent(content: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn IsTokenUnchanged(currentValue: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, newValue: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            static fn MergeEnumerableContent(target: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>, content: __il::Gc<crate::System::Collections::IEnumerable>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonMergeSettings>);
            abstract(92) fn MergeItem(content: __il::Gc<__il::Il2CppObject>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonMergeSettings>);
            inst fn Merge_Il2CppObject0(content: __il::Gc<__il::Il2CppObject>) = "Merge";
            inst fn Merge_JsonMergeSettings1(content: __il::Gc<__il::Il2CppObject>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonMergeSettings>) = "Merge";
            ctor fn New_0();
            ctor fn New_JContainer_JsonCloneSettings1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>);
            virtual(77) fn OnAddingNew(e: __il::Gc<crate::System::ComponentModel::AddingNewEventArgs>);
            virtual(79) fn OnCollectionChanged(e: __il::Gc<crate::System::Collections::Specialized::NotifyCollectionChangedEventArgs>);
            virtual(78) fn OnListChanged(e: __il::Gc<crate::System::ComponentModel::ListChangedEventArgs>);
            inst fn ReadContentFrom(r: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>);
            inst fn ReadContentFromAsync(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn ReadProperty(r: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>, lineInfo: __il::Gc<crate::Newtonsoft::Json::IJsonLineInfo>, parent: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JProperty>;
            inst fn ReadTokenFrom(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, options: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>);
            inst fn ReadTokenFromAsync(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, options: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn RemoveAll();
            virtual(83) fn RemoveItem(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            virtual(82) fn RemoveItemAt(index: i32);
            inst fn ReplaceAll(content: __il::Gc<__il::Il2CppObject>);
            virtual(87) fn ReplaceItem(existing: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, replacement: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            virtual(85) fn SetItem(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn System_Collections_Generic_ICollection_Newtonsoft_Json_Linq_JToken__Add(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) = "System.Collections.Generic.ICollection<Newtonsoft.Json.Linq.JToken>.Add";
            inst fn System_Collections_Generic_ICollection_Newtonsoft_Json_Linq_JToken__Clear() = "System.Collections.Generic.ICollection<Newtonsoft.Json.Linq.JToken>.Clear";
            inst fn System_Collections_Generic_ICollection_Newtonsoft_Json_Linq_JToken__Contains(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool = "System.Collections.Generic.ICollection<Newtonsoft.Json.Linq.JToken>.Contains";
            inst fn System_Collections_Generic_ICollection_Newtonsoft_Json_Linq_JToken__CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, arrayIndex: i32) = "System.Collections.Generic.ICollection<Newtonsoft.Json.Linq.JToken>.CopyTo";
            inst fn System_Collections_Generic_ICollection_Newtonsoft_Json_Linq_JToken__Remove(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool = "System.Collections.Generic.ICollection<Newtonsoft.Json.Linq.JToken>.Remove";
            inst fn System_Collections_Generic_ICollection_Newtonsoft_Json_Linq_JToken__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<Newtonsoft.Json.Linq.JToken>.get_IsReadOnly";
            inst fn System_Collections_Generic_IList_Newtonsoft_Json_Linq_JToken__IndexOf(item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32 = "System.Collections.Generic.IList<Newtonsoft.Json.Linq.JToken>.IndexOf";
            inst fn System_Collections_Generic_IList_Newtonsoft_Json_Linq_JToken__Insert(index: i32, item: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) = "System.Collections.Generic.IList<Newtonsoft.Json.Linq.JToken>.Insert";
            inst fn System_Collections_Generic_IList_Newtonsoft_Json_Linq_JToken__RemoveAt(index: i32) = "System.Collections.Generic.IList<Newtonsoft.Json.Linq.JToken>.RemoveAt";
            inst fn System_Collections_Generic_IList_Newtonsoft_Json_Linq_JToken__get_Item(index: i32) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "System.Collections.Generic.IList<Newtonsoft.Json.Linq.JToken>.get_Item";
            inst fn System_Collections_Generic_IList_Newtonsoft_Json_Linq_JToken__set_Item(index: i32, value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) = "System.Collections.Generic.IList<Newtonsoft.Json.Linq.JToken>.set_Item";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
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
            inst fn System_ComponentModel_IBindingList_AddIndex(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) = "System.ComponentModel.IBindingList.AddIndex";
            inst fn System_ComponentModel_IBindingList_AddNew() -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.IBindingList.AddNew";
            inst fn System_ComponentModel_IBindingList_ApplySort(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>, direction: crate::System::ComponentModel::ListSortDirection) = "System.ComponentModel.IBindingList.ApplySort";
            inst fn System_ComponentModel_IBindingList_Find(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>, key: __il::Gc<__il::Il2CppObject>) -> i32 = "System.ComponentModel.IBindingList.Find";
            inst fn System_ComponentModel_IBindingList_RemoveIndex(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) = "System.ComponentModel.IBindingList.RemoveIndex";
            inst fn System_ComponentModel_IBindingList_RemoveSort() = "System.ComponentModel.IBindingList.RemoveSort";
            inst fn System_ComponentModel_IBindingList_get_AllowEdit() -> bool = "System.ComponentModel.IBindingList.get_AllowEdit";
            inst fn System_ComponentModel_IBindingList_get_AllowNew() -> bool = "System.ComponentModel.IBindingList.get_AllowNew";
            inst fn System_ComponentModel_IBindingList_get_AllowRemove() -> bool = "System.ComponentModel.IBindingList.get_AllowRemove";
            inst fn System_ComponentModel_IBindingList_get_IsSorted() -> bool = "System.ComponentModel.IBindingList.get_IsSorted";
            inst fn System_ComponentModel_IBindingList_get_SortDirection() -> crate::System::ComponentModel::ListSortDirection = "System.ComponentModel.IBindingList.get_SortDirection";
            inst fn System_ComponentModel_IBindingList_get_SortProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor> = "System.ComponentModel.IBindingList.get_SortProperty";
            inst fn System_ComponentModel_IBindingList_get_SupportsChangeNotification() -> bool = "System.ComponentModel.IBindingList.get_SupportsChangeNotification";
            inst fn System_ComponentModel_IBindingList_get_SupportsSearching() -> bool = "System.ComponentModel.IBindingList.get_SupportsSearching";
            inst fn System_ComponentModel_IBindingList_get_SupportsSorting() -> bool = "System.ComponentModel.IBindingList.get_SupportsSorting";
            inst fn System_ComponentModel_ITypedList_GetItemProperties(listAccessors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ITypedList.GetItemProperties";
            inst fn System_ComponentModel_ITypedList_GetListName(listAccessors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>) -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ITypedList.GetListName";
            inst fn TryAdd(content: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn TryAddInternal(index: i32, content: __il::Gc<__il::Il2CppObject>, skipParentCheck: bool, copyAnnotations: bool) -> bool;
            inst fn ValidateContent(content: __il::Gc<__il::Il2CppObject>);
            virtual(90) fn ValidateToken(o: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, existing: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            virtual(23) fn Values<T>() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_JContainer_JsonCloneSettings1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) = ".ctor";
            inst fn add_AddingNew(value: __il::Gc<crate::System::ComponentModel::AddingNewEventHandler>);
            inst fn add_CollectionChanged(value: __il::Gc<crate::System::Collections::Specialized::NotifyCollectionChangedEventHandler>);
            inst fn add_ListChanged(value: __il::Gc<crate::System::ComponentModel::ListChangedEventHandler>);
            abstract(75) fn get_ChildrenTokens() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn get_Count() -> i32;
            virtual(20) fn get_First() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            virtual(16) fn get_HasValues() -> bool;
            virtual(21) fn get_Last() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn remove_AddingNew(value: __il::Gc<crate::System::ComponentModel::AddingNewEventHandler>);
            inst fn remove_CollectionChanged(value: __il::Gc<crate::System::Collections::Specialized::NotifyCollectionChangedEventHandler>);
            inst fn remove_ListChanged(value: __il::Gc<crate::System::ComponentModel::ListChangedEventHandler>);
        }
    }
}
