use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRow")]
cordl_type! {
    #[il2cpp("System.Data", "DataRow", feature = "System+Data+DataRow")]
    class DataRow: __il::Il2CppObject {
        fields {
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _columns: __il::Gc<crate::System::Data::DataColumnCollection>,
            pub _oldRecord: i32,
            pub _newRecord: i32,
            pub _tempRecord: i32,
            pub _rowID: i64,
            pub _action: crate::System::Data::DataRowAction,
            pub _inChangingEvent: bool,
            pub _inDeletingEvent: bool,
            pub _inCascade: bool,
            pub _lastChangedColumn: __il::Gc<crate::System::Data::DataColumn>,
            pub _countColumnChange: i32,
            pub _error: __il::Gc<crate::System::Data::DataError>,
            pub _rbTreeNodeId: i32,
            pub _objectID: i32,
        }
        methods {
            inst fn AcceptChanges();
            inst fn BeginEdit();
            inst fn BeginEditInternal() -> bool;
            inst fn CancelEdit();
            inst fn CheckColumn(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn CheckForLoops(rel: __il::Gc<crate::System::Data::DataRelation>);
            inst fn CheckInTable();
            inst fn ClearError(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn ClearErrors();
            inst fn CopyValuesIntoStore(storeList: __il::Gc<crate::System::Collections::ArrayList>, nullbitList: __il::Gc<crate::System::Collections::ArrayList>, storeIndex: i32) -> i32;
            inst fn Delete();
            inst fn EndEdit();
            inst fn GetChildRows_DataRelation0(relation: __il::Gc<crate::System::Data::DataRelation>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>> = "GetChildRows";
            inst fn GetChildRows_DataRowVersion1(relation: __il::Gc<crate::System::Data::DataRelation>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>> = "GetChildRows";
            inst fn GetColumnError(column: __il::Gc<crate::System::Data::DataColumn>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetColumnValues_DataRowVersion1(columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetColumnValues";
            inst fn GetColumnValues_Il2CppArray0(columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetColumnValues";
            inst fn GetColumnsInError() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn GetCurrentRecordNo() -> i32;
            inst fn GetDataColumn(columnName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataColumn>;
            inst fn GetDefaultRecord() -> i32;
            inst fn GetDefaultRowVersion(viewState: crate::System::Data::DataViewRowState) -> crate::System::Data::DataRowVersion;
            inst fn GetKeyValues_DataKey0(key: crate::System::Data::DataKey) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetKeyValues";
            inst fn GetKeyValues_DataRowVersion1(key: crate::System::Data::DataKey, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetKeyValues";
            inst fn GetNestedParentCount() -> i32;
            inst fn GetNestedParentRow(version: crate::System::Data::DataRowVersion) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn GetOriginalRecordNo() -> i32;
            inst fn GetParentRow_DataRelation0(relation: __il::Gc<crate::System::Data::DataRelation>) -> __il::Gc<crate::System::Data::DataRow> = "GetParentRow";
            inst fn GetParentRow_DataRowVersion1(relation: __il::Gc<crate::System::Data::DataRelation>, version: crate::System::Data::DataRowVersion) -> __il::Gc<crate::System::Data::DataRow> = "GetParentRow";
            inst fn GetParentRows_DataRelation0(relation: __il::Gc<crate::System::Data::DataRelation>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>> = "GetParentRows";
            inst fn GetParentRows_DataRowVersion1(relation: __il::Gc<crate::System::Data::DataRelation>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>> = "GetParentRows";
            inst fn GetProposedRecordNo() -> i32;
            inst fn GetRecordFromVersion(version: crate::System::Data::DataRowVersion) -> i32;
            inst fn GetRecordState(record: i32) -> crate::System::Data::DataViewRowState;
            inst fn HasKeyChanged_DataKey0(key: crate::System::Data::DataKey) -> bool = "HasKeyChanged";
            inst fn HasKeyChanged_DataRowVersion_DataRowVersion1(key: crate::System::Data::DataKey, version1: crate::System::Data::DataRowVersion, version2: crate::System::Data::DataRowVersion) -> bool = "HasKeyChanged";
            inst fn HasVersion(version: crate::System::Data::DataRowVersion) -> bool;
            inst fn HaveValuesChanged_DataRowVersion_DataRowVersion1(columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, version1: crate::System::Data::DataRowVersion, version2: crate::System::Data::DataRowVersion) -> bool = "HaveValuesChanged";
            inst fn HaveValuesChanged_Il2CppArray0(columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>) -> bool = "HaveValuesChanged";
            ctor fn New(builder: __il::Gc<crate::System::Data::DataRowBuilder>);
            inst fn RejectChanges();
            inst fn ResetLastChangedColumn();
            inst fn RowErrorChanged();
            inst fn SetColumnError_DataColumn1(column: __il::Gc<crate::System::Data::DataColumn>, error: __il::Gc<__il::Il2CppString>) = "SetColumnError";
            inst fn SetColumnError_i32_0(columnIndex: i32, error: __il::Gc<__il::Il2CppString>) = "SetColumnError";
            inst fn SetKeyValues(key: crate::System::Data::DataKey, keyValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn SetNestedParentRow(parentRow: __il::Gc<crate::System::Data::DataRow>, setNonNested: bool);
            inst fn SetParentRowToDBNull_0() = "SetParentRowToDBNull";
            inst fn SetParentRowToDBNull_DataRelation1(relation: __il::Gc<crate::System::Data::DataRelation>) = "SetParentRowToDBNull";
            inst fn _ctor(builder: __il::Gc<crate::System::Data::DataRowBuilder>) = ".ctor";
            inst fn get_HasErrors() -> bool;
            inst fn get_HasPropertyChanged() -> bool;
            inst fn get_Item_DataColumn0(column: __il::Gc<crate::System::Data::DataColumn>) -> __il::Gc<__il::Il2CppObject> = "get_Item";
            inst fn get_Item_DataRowVersion1(column: __il::Gc<crate::System::Data::DataColumn>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "get_Item";
            inst fn get_LastChangedColumn() -> __il::Gc<crate::System::Data::DataColumn>;
            inst fn get_RBTreeNodeId() -> i32;
            inst fn get_RowError() -> __il::Gc<__il::Il2CppString>;
            inst fn get_RowState() -> crate::System::Data::DataRowState;
            inst fn get_Table() -> __il::Gc<crate::System::Data::DataTable>;
            inst fn get_rowID() -> i64;
            inst fn set_ItemArray(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_Item_DataColumn1(column: __il::Gc<crate::System::Data::DataColumn>, value: __il::Gc<__il::Il2CppObject>) = "set_Item";
            inst fn set_Item_Il2CppString0(columnName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) = "set_Item";
            inst fn set_LastChangedColumn(value: __il::Gc<crate::System::Data::DataColumn>);
            inst fn set_RBTreeNodeId(value: i32);
            inst fn set_RowError(value: __il::Gc<__il::Il2CppString>);
            inst fn set_rowID(value: i64);
        }
    }
}
