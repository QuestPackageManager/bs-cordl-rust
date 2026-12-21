use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Index")]
cordl_type! {
    #[il2cpp("System.Data", "Index", feature = "System+Data+Index")]
    class Index: __il::Il2CppObject {
        fields {
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _indexFields: __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>,
            pub _comparison: __il::Gc<crate::System::Comparison_1<__il::Gc<crate::System::Data::DataRow>>>,
            pub _recordStates: crate::System::Data::DataViewRowState,
            pub _rowFilter: __il::Gc<crate::System::WeakReference>,
            pub _records: __il::Gc<crate::System::Data::Index_IndexTree>,
            pub _recordCount: i32,
            pub _refCount: i32,
            pub _listeners: __il::Gc<crate::System::Data::Listeners_1<__il::Gc<crate::System::Data::DataViewListener>>>,
            pub _suspendEvents: bool,
            pub _isSharable: bool,
            pub _hasRemoteAggregate: bool,
            pub _objectID: i32,
        }
        types {
            #[cfg(feature = "System+Data+Index+IndexTree")]
            pub IndexTree = crate::System::Data::Index_IndexTree;
        }
        methods {
            inst fn AcceptRecord_IFilter1(record: i32, filter: __il::Gc<crate::System::Data::IFilter>) -> bool = "AcceptRecord";
            inst fn AcceptRecord_i32_0(record: i32) -> bool = "AcceptRecord";
            inst fn AddRef();
            inst fn ApplyChangeAction(record: i32, action: i32, changeRecord: i32);
            inst fn CheckUnique() -> bool;
            inst fn CompareDataRows(record1: i32, record2: i32) -> i32;
            inst fn CompareDuplicateRecords(record1: i32, record2: i32) -> i32;
            inst fn CompareRecordToKey(record1: i32, vals: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> i32;
            inst fn CompareRecords(record1: i32, record2: i32) -> i32;
            inst fn DeleteRecordFromIndex(recordIndex: i32);
            inst fn DeleteRecord__cordl_bool1(recordIndex: i32, fireEvent: bool) = "DeleteRecord";
            inst fn DeleteRecord_i32_0(recordIndex: i32) = "DeleteRecord";
            inst fn Equal(indexDesc: __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>, recordStates: crate::System::Data::DataViewRowState, rowFilter: __il::Gc<crate::System::Data::IFilter>) -> bool;
            inst fn FindNodeByKey(originalKey: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn FindNodeByKeyRecord(record: i32) -> i32;
            inst fn FindNodeByKeys(originalKey: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> i32;
            inst fn FindRecords_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> crate::System::Data::Range = "FindRecords";
            inst fn FindRecords_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::Range = "FindRecords";
            inst fn FireResetEvent();
            static fn GetAllFields(columns: __il::Gc<crate::System::Data::DataColumnCollection>) -> __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>;
            inst fn GetChangeAction(oldState: crate::System::Data::DataViewRowState, newState: crate::System::Data::DataViewRowState) -> i32;
            inst fn GetEnumerator(startIndex: i32) -> crate::System::Data::RBTree_1_RBTreeEnumerator<i32>;
            inst fn GetIndex_i32_0(record: i32) -> i32 = "GetIndex";
            inst fn GetIndex_i32_1(record: i32, changeRecord: i32) -> i32 = "GetIndex";
            inst fn GetRangeFromNode(nodeId: i32) -> crate::System::Data::Range;
            inst fn GetRecord(recordIndex: i32) -> i32;
            static fn GetReplaceAction(oldState: crate::System::Data::DataViewRowState) -> i32;
            inst fn GetRow(i: i32) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn GetRows_Il2CppArray0(values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>> = "GetRows";
            inst fn GetRows_Range1(range: crate::System::Data::Range) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>> = "GetRows";
            inst fn GetUniqueKeyValues_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetUniqueKeyValues";
            inst fn GetUniqueKeyValues_List_1_i32_1(list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>>, curNodeId: i32) = "GetUniqueKeyValues";
            static fn IndexOfReference<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, item: T) -> i32;
            inst fn InitRecords(filter: __il::Gc<crate::System::Data::IFilter>);
            inst fn InsertRecord(record: i32, fireEvent: bool) -> i32;
            inst fn InsertRecordToIndex(record: i32) -> i32;
            inst fn IsKeyInIndex_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> bool = "IsKeyInIndex";
            inst fn IsKeyInIndex_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>) -> bool = "IsKeyInIndex";
            inst fn IsKeyRecordInIndex(record: i32) -> bool;
            inst fn ListChangedAdd(listener: __il::Gc<crate::System::Data::DataViewListener>);
            inst fn ListChangedRemove(listener: __il::Gc<crate::System::Data::DataViewListener>);
            inst fn MaintainDataView(changedType: crate::System::ComponentModel::ListChangedType, record: i32, trackAddRemove: bool);
            ctor fn New_Comparison_1_DataViewRowState_IFilter1(table: __il::Gc<crate::System::Data::DataTable>, comparison: __il::Gc<crate::System::Comparison_1<__il::Gc<crate::System::Data::DataRow>>>, recordStates: crate::System::Data::DataViewRowState, rowFilter: __il::Gc<crate::System::Data::IFilter>);
            ctor fn New_Il2CppArray_Comparison_1_DataViewRowState_IFilter2(table: __il::Gc<crate::System::Data::DataTable>, indexFields: __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>, comparison: __il::Gc<crate::System::Comparison_1<__il::Gc<crate::System::Data::DataRow>>>, recordStates: crate::System::Data::DataViewRowState, rowFilter: __il::Gc<crate::System::Data::IFilter>);
            ctor fn New_Il2CppArray_DataViewRowState_IFilter0(table: __il::Gc<crate::System::Data::DataTable>, indexFields: __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>, recordStates: crate::System::Data::DataViewRowState, rowFilter: __il::Gc<crate::System::Data::IFilter>);
            inst fn OnListChanged_ListChangedEventArgs2(e: __il::Gc<crate::System::ComponentModel::ListChangedEventArgs>) = "OnListChanged";
            inst fn OnListChanged_ListChangedType_i32_1(changedType: crate::System::ComponentModel::ListChangedType, index: i32) = "OnListChanged";
            inst fn OnListChanged_ListChangedType_i32_i32_0(changedType: crate::System::ComponentModel::ListChangedType, newIndex: i32, oldIndex: i32) = "OnListChanged";
            inst fn RecordChanged_i32_0(record: i32) = "RecordChanged";
            inst fn RecordChanged_i32_1(oldIndex: i32, newIndex: i32) = "RecordChanged";
            inst fn RecordStateChanged_i32_DataViewRowState_DataViewRowState0(record: i32, oldState: crate::System::Data::DataViewRowState, newState: crate::System::Data::DataViewRowState) = "RecordStateChanged";
            inst fn RecordStateChanged_i32_DataViewRowState_DataViewRowState1(oldRecord: i32, oldOldState: crate::System::Data::DataViewRowState, oldNewState: crate::System::Data::DataViewRowState, newRecord: i32, newOldState: crate::System::Data::DataViewRowState, newNewState: crate::System::Data::DataViewRowState) = "RecordStateChanged";
            inst fn RemoveRef() -> i32;
            inst fn Reset();
            inst fn _ctor_Comparison_1_DataViewRowState_IFilter1(table: __il::Gc<crate::System::Data::DataTable>, comparison: __il::Gc<crate::System::Comparison_1<__il::Gc<crate::System::Data::DataRow>>>, recordStates: crate::System::Data::DataViewRowState, rowFilter: __il::Gc<crate::System::Data::IFilter>) = ".ctor";
            inst fn _ctor_Il2CppArray_Comparison_1_DataViewRowState_IFilter2(table: __il::Gc<crate::System::Data::DataTable>, indexFields: __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>, comparison: __il::Gc<crate::System::Comparison_1<__il::Gc<crate::System::Data::DataRow>>>, recordStates: crate::System::Data::DataViewRowState, rowFilter: __il::Gc<crate::System::Data::IFilter>) = ".ctor";
            inst fn _ctor_Il2CppArray_DataViewRowState_IFilter0(table: __il::Gc<crate::System::Data::DataTable>, indexFields: __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>, recordStates: crate::System::Data::DataViewRowState, rowFilter: __il::Gc<crate::System::Data::IFilter>) = ".ctor";
            inst fn get_DoListChanged() -> bool;
            inst fn get_HasDuplicates() -> bool;
            inst fn get_HasRemoteAggregate() -> bool;
            inst fn get_ObjectID() -> i32;
            inst fn get_RecordCount() -> i32;
            inst fn get_RecordStates() -> crate::System::Data::DataViewRowState;
            inst fn get_RefCount() -> i32;
            inst fn get_RowFilter() -> __il::Gc<crate::System::Data::IFilter>;
            inst fn get_Table() -> __il::Gc<crate::System::Data::DataTable>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+Index+IndexTree")]
cordl_type! {
    #[il2cpp("System.Data", "Index/IndexTree", feature = "System+Data+Index+IndexTree")]
    class Index_IndexTree: crate::System::Data::RBTree_1<i32> {
        fields {
            pub _index: __il::Gc<crate::System::Data::Index>,
        }
        methods {
            virtual(5) fn CompareNode(record1: i32, record2: i32) -> i32;
            virtual(6) fn CompareSateliteTreeNode(record1: i32, record2: i32) -> i32;
            ctor fn New(index: __il::Gc<crate::System::Data::Index>);
            inst fn _ctor(index: __il::Gc<crate::System::Data::Index>) = ".ctor";
        }
    }
}
