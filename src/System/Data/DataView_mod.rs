use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataView")]
cordl_type! {
    #[il2cpp("System.Data", "DataView", feature = "System+Data+DataView")]
    class DataView: crate::System::ComponentModel::MarshalByValueComponent {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
            crate::System::ComponentModel::IBindingList,
            crate::System::ComponentModel::ITypedList,
        }
        fields {
            pub _dataViewManager: __il::Gc<crate::System::Data::DataViewManager>,
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _locked: bool,
            pub _index: __il::Gc<crate::System::Data::Index>,
            pub _findIndexes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Data::Index>>>,
            pub _sort: __il::Gc<__il::Il2CppString>,
            pub _comparison: __il::Gc<crate::System::Comparison_1<__il::Gc<crate::System::Data::DataRow>>>,
            pub _rowFilter: __il::Gc<crate::System::Data::IFilter>,
            pub _recordStates: crate::System::Data::DataViewRowState,
            pub _shouldOpen: bool,
            pub _open: bool,
            pub _allowNew: bool,
            pub _allowEdit: bool,
            pub _allowDelete: bool,
            pub _applyDefaultSort: bool,
            pub _addNewRow: __il::Gc<crate::System::Data::DataRow>,
            pub _addNewMoved: __il::Gc<crate::System::ComponentModel::ListChangedEventArgs>,
            pub _onListChanged: __il::Gc<crate::System::ComponentModel::ListChangedEventHandler>,
            pub _delayedSort: __il::Gc<__il::Il2CppString>,
            pub _delayedRecordStates: crate::System::Data::DataViewRowState,
            pub _fInitInProgress: bool,
            pub _fEndInitInProgress: bool,
            pub _rowViewCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Data::DataRow>, __il::Gc<crate::System::Data::DataRowView>>>,
            pub _rowViewBuffer: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Data::DataRow>, __il::Gc<crate::System::Data::DataRowView>>>,
            pub _dvListener: __il::Gc<crate::System::Data::DataViewListener>,
            pub _objectID: i32,
        }
        types {
            #[cfg(feature = "System+Data+DataView+DataRowReferenceComparer")]
            pub DataRowReferenceComparer = crate::System::Data::DataView_DataRowReferenceComparer;
        }
        methods {
            virtual(43) fn AddNew() -> __il::Gc<crate::System::Data::DataRowView>;
            inst fn CheckOpen();
            inst fn CheckSort(sort: __il::Gc<__il::Il2CppString>);
            inst fn ChildRelationCollectionChanged(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn Close();
            virtual(49) fn ColumnCollectionChanged(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn ColumnCollectionChangedInternal(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn CopyTo_Array0(array: __il::Gc<crate::System::Array>, index: i32) = "CopyTo";
            inst fn CopyTo_Il2CppArray1(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRowView>>>, index: i32) = "CopyTo";
            inst fn CreateSortString(property: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>, direction: crate::System::ComponentModel::ListSortDirection) -> __il::Gc<__il::Il2CppString>;
            inst fn Delete_DataRow1(row: __il::Gc<crate::System::Data::DataRow>) = "Delete";
            inst fn Delete_i32_0(index: i32) = "Delete";
            virtual(8) fn Dispose(disposing: bool);
            inst fn FinishAddNew(success: bool);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(44) fn GetFilter() -> __il::Gc<crate::System::Data::IFilter>;
            inst fn GetFindIndex(column: __il::Gc<__il::Il2CppString>, keepIndex: bool) -> __il::Gc<crate::System::Data::Index>;
            inst fn GetRecord(recordIndex: i32) -> i32;
            inst fn GetRow(index: i32) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn GetRowView_DataRow1(dr: __il::Gc<crate::System::Data::DataRow>) -> __il::Gc<crate::System::Data::DataRowView> = "GetRowView";
            inst fn GetRowView_i32_0(record: i32) -> __il::Gc<crate::System::Data::DataRowView> = "GetRowView";
            inst fn GetSortProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor>;
            virtual(45) fn IndexListChanged(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::ListChangedEventArgs>);
            inst fn IndexListChangedInternal(e: __il::Gc<crate::System::ComponentModel::ListChangedEventArgs>);
            inst fn IndexOf(rowview: __il::Gc<crate::System::Data::DataRowView>) -> i32;
            inst fn IndexOfDataRowView(rowview: __il::Gc<crate::System::Data::DataRowView>) -> i32;
            inst fn MaintainDataView(changedType: crate::System::ComponentModel::ListChangedType, row: __il::Gc<crate::System::Data::DataRow>, trackAddRemove: bool);
            ctor fn New_DataTable1(table: __il::Gc<crate::System::Data::DataTable>);
            ctor fn New__cordl_bool0(table: __il::Gc<crate::System::Data::DataTable>, locked: bool);
            virtual(46) fn OnListChanged(e: __il::Gc<crate::System::ComponentModel::ListChangedEventArgs>);
            inst fn ParentRelationCollectionChanged(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn Reset();
            inst fn ResetRowViewCache();
            inst fn SetDataViewManager(dataViewManager: __il::Gc<crate::System::Data::DataViewManager>);
            virtual(47) fn SetIndex(newSort: __il::Gc<__il::Il2CppString>, newRowStates: crate::System::Data::DataViewRowState, newRowFilter: __il::Gc<crate::System::Data::IFilter>);
            inst fn SetIndex2(newSort: __il::Gc<__il::Il2CppString>, newRowStates: crate::System::Data::DataViewRowState, newRowFilter: __il::Gc<crate::System::Data::IFilter>, fireEvent: bool);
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
            inst fn System_Collections_IList_get_Item(recordIndex: i32) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IList.get_Item";
            inst fn System_Collections_IList_set_Item(recordIndex: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.set_Item";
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
            inst fn UpdateIndex_0() = "UpdateIndex";
            virtual(48) fn UpdateIndex__cordl_bool1(force: bool) = "UpdateIndex";
            inst fn UpdateIndex__cordl_bool__cordl_bool2(force: bool, fireEvent: bool) = "UpdateIndex";
            inst fn _ctor_DataTable1(table: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
            inst fn _ctor__cordl_bool0(table: __il::Gc<crate::System::Data::DataTable>, locked: bool) = ".ctor";
            inst fn get_AllowDelete() -> bool;
            inst fn get_AllowEdit() -> bool;
            inst fn get_AllowNew() -> bool;
            inst fn get_Count() -> i32;
            inst fn get_CountFromIndex() -> i32;
            inst fn get_DataViewManager() -> __il::Gc<crate::System::Data::DataViewManager>;
            inst fn get_IsOpen() -> bool;
            inst fn get_Item(recordIndex: i32) -> __il::Gc<crate::System::Data::DataRowView>;
            inst fn get_ObjectID() -> i32;
            inst fn get_RowStateFilter() -> crate::System::Data::DataViewRowState;
            inst fn get_Sort() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SortComparison() -> __il::Gc<crate::System::Comparison_1<__il::Gc<crate::System::Data::DataRow>>>;
            inst fn get_Table() -> __il::Gc<crate::System::Data::DataTable>;
            inst fn set_Sort(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+DataView+DataRowReferenceComparer")]
cordl_type! {
    #[il2cpp("System.Data", "DataView/DataRowReferenceComparer", feature = "System+Data+DataView+DataRowReferenceComparer")]
    class DataView_DataRowReferenceComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<crate::System::Data::DataRow>>,
        }
        methods {
            inst fn Equals(x: __il::Gc<crate::System::Data::DataRow>, y: __il::Gc<crate::System::Data::DataRow>) -> bool;
            inst fn GetHashCode(obj: __il::Gc<crate::System::Data::DataRow>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
