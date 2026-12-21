use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataTable")]
cordl_type! {
    #[il2cpp("System.Data", "DataTable", feature = "System+Data+DataTable")]
    class DataTable: crate::System::ComponentModel::MarshalByValueComponent {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub _dataSet: __il::Gc<crate::System::Data::DataSet>,
            pub _defaultView: __il::Gc<crate::System::Data::DataView>,
            pub _nextRowID: i64,
            pub _rowCollection: __il::Gc<crate::System::Data::DataRowCollection>,
            pub _columnCollection: __il::Gc<crate::System::Data::DataColumnCollection>,
            pub _constraintCollection: __il::Gc<crate::System::Data::ConstraintCollection>,
            pub _elementColumnCount: i32,
            pub _parentRelationsCollection: __il::Gc<crate::System::Data::DataRelationCollection>,
            pub _childRelationsCollection: __il::Gc<crate::System::Data::DataRelationCollection>,
            pub _recordManager: __il::Gc<crate::System::Data::RecordManager>,
            pub _indexes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::Index>>>,
            pub _shadowIndexes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::Index>>>,
            pub _shadowCount: i32,
            pub _extendedProperties: __il::Gc<crate::System::Data::PropertyCollection>,
            pub _tableName: __il::Gc<__il::Il2CppString>,
            pub _tableNamespace: __il::Gc<__il::Il2CppString>,
            pub _tablePrefix: __il::Gc<__il::Il2CppString>,
            pub _displayExpression: __il::Gc<crate::System::Data::DataExpression>,
            pub _fNestedInDataset: bool,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub _cultureUserSet: bool,
            pub _compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>,
            pub _compareFlags: crate::System::Globalization::CompareOptions,
            pub _formatProvider: __il::Gc<crate::System::IFormatProvider>,
            pub _hashCodeProvider: __il::Gc<crate::System::StringComparer>,
            pub _caseSensitive: bool,
            pub _caseSensitiveUserSet: bool,
            pub _encodedTableName: __il::Gc<__il::Il2CppString>,
            pub _xmlText: __il::Gc<crate::System::Data::DataColumn>,
            pub _colUnique: __il::Gc<crate::System::Data::DataColumn>,
            pub _minOccurs: crate::System::Decimal,
            pub _maxOccurs: crate::System::Decimal,
            pub _repeatableElement: bool,
            pub _typeName: __il::Gc<__il::Il2CppObject>,
            pub _primaryKey: __il::Gc<crate::System::Data::UniqueConstraint>,
            pub _primaryIndex: __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>,
            pub _delayedSetPrimaryKey: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>,
            pub _loadIndex: __il::Gc<crate::System::Data::Index>,
            pub _loadIndexwithOriginalAdded: __il::Gc<crate::System::Data::Index>,
            pub _loadIndexwithCurrentDeleted: __il::Gc<crate::System::Data::Index>,
            pub _suspendIndexEvents: i32,
            pub _inDataLoad: bool,
            pub _schemaLoading: bool,
            pub _enforceConstraints: bool,
            pub _suspendEnforceConstraints: bool,
            pub fInitInProgress: bool,
            pub _inLoad: bool,
            pub _fInLoadDiffgram: bool,
            pub _isTypedDataTable: u8,
            pub _emptyDataRowArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>>,
            pub _propertyDescriptorCollectionCache: __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>,
            pub _nestedParentRelations: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRelation>>>,
            pub _dependentColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>,
            pub _mergingData: bool,
            pub _onRowChangedDelegate: __il::Gc<crate::System::Data::DataRowChangeEventHandler>,
            pub _onRowChangingDelegate: __il::Gc<crate::System::Data::DataRowChangeEventHandler>,
            pub _onRowDeletingDelegate: __il::Gc<crate::System::Data::DataRowChangeEventHandler>,
            pub _onRowDeletedDelegate: __il::Gc<crate::System::Data::DataRowChangeEventHandler>,
            pub _onColumnChangedDelegate: __il::Gc<crate::System::Data::DataColumnChangeEventHandler>,
            pub _onColumnChangingDelegate: __il::Gc<crate::System::Data::DataColumnChangeEventHandler>,
            pub _onTableClearingDelegate: __il::Gc<crate::System::Data::DataTableClearEventHandler>,
            pub _onTableClearedDelegate: __il::Gc<crate::System::Data::DataTableClearEventHandler>,
            pub _onTableNewRowDelegate: __il::Gc<crate::System::Data::DataTableNewRowEventHandler>,
            pub _onPropertyChangingDelegate: __il::Gc<crate::System::ComponentModel::PropertyChangedEventHandler>,
            pub _rowBuilder: __il::Gc<crate::System::Data::DataRowBuilder>,
            pub _delayedViews: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataView>>>,
            pub _dataViewListeners: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataViewListener>>>,
            pub _rowDiffId: __il::Gc<crate::System::Collections::Hashtable>,
            pub _indexesLock: __il::Gc<crate::System::Threading::ReaderWriterLockSlim>,
            pub _ukColumnPositionForInference: i32,
            pub _remotingFormat: crate::System::Data::SerializationFormat,
            pub _objectID: i32,
        }
        types {
            #[cfg(feature = "System+Data+DataTable+DSRowDiffIdUsageSection")]
            pub DSRowDiffIdUsageSection = crate::System::Data::DataTable_DSRowDiffIdUsageSection;
            #[cfg(feature = "System+Data+DataTable+RowDiffIdUsageSection")]
            pub RowDiffIdUsageSection = crate::System::Data::DataTable_RowDiffIdUsageSection;
        }
        methods {
            inst fn AddDependentColumn(expressionColumn: __il::Gc<crate::System::Data::DataColumn>);
            inst fn AddForeignKey(parentKey: __il::Gc<crate::System::Data::DataColumn>) -> __il::Gc<crate::System::Data::DataColumn>;
            inst fn AddRow(row: __il::Gc<crate::System::Data::DataRow>, proposedID: i32);
            inst fn AddUniqueKey_1() -> __il::Gc<crate::System::Data::DataColumn> = "AddUniqueKey";
            inst fn AddUniqueKey_i32_0(position: i32) -> __il::Gc<crate::System::Data::DataColumn> = "AddUniqueKey";
            inst fn CacheNestedParent();
            inst fn CascadeAll(row: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction);
            inst fn CheckCascadingNamespaceConflict(realNamespace: __il::Gc<__il::Il2CppString>);
            inst fn CheckForClosureOnExpressionTables(tableList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataTable>>>) -> bool;
            inst fn CheckForClosureOnExpressions(dt: __il::Gc<crate::System::Data::DataTable>, writeHierarchy: bool) -> bool;
            inst fn CheckNamespaceValidityForNestedParentRelations(ns: __il::Gc<__il::Il2CppString>, parentTable: __il::Gc<crate::System::Data::DataTable>);
            inst fn CheckNamespaceValidityForNestedRelations(realNamespace: __il::Gc<__il::Il2CppString>);
            inst fn CheckNotModifying(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn Clear_0() = "Clear";
            inst fn Clear__cordl_bool1(clearAll: bool) = "Clear";
            inst fn CloneHierarchy(sourceTable: __il::Gc<crate::System::Data::DataTable>, ds: __il::Gc<crate::System::Data::DataSet>, visitedMap: __il::Gc<crate::System::Collections::Hashtable>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn CloneTo(clone: __il::Gc<crate::System::Data::DataTable>, cloneDS: __il::Gc<crate::System::Data::DataSet>, skipExpressionColumns: bool) -> __il::Gc<crate::System::Data::DataTable>;
            virtual(16) fn Clone_0() -> __il::Gc<crate::System::Data::DataTable> = "Clone";
            inst fn Clone_DataSet1(cloneDS: __il::Gc<crate::System::Data::DataSet>) -> __il::Gc<crate::System::Data::DataTable> = "Clone";
            inst fn CommitRow(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn Compare_CompareInfo1(s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>, comparer: __il::Gc<crate::System::Globalization::CompareInfo>) -> i32 = "Compare";
            inst fn Compare_Il2CppString_Il2CppString0(s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>) -> i32 = "Compare";
            inst fn ConvertToRowError(rowIndex: i32, rowErrors: __il::Gc<crate::System::Collections::Hashtable>, colErrors: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn ConvertToRowState(bitStates: __il::Gc<crate::System::Collections::BitArray>, bitIndex: i32) -> crate::System::Data::DataRowState;
            inst fn CreateEmptyRow() -> __il::Gc<crate::System::Data::DataRow>;
            virtual(15) fn CreateInstance() -> __il::Gc<crate::System::Data::DataTable>;
            inst fn CreateRelationList(tableList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataTable>>>, relationList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataRelation>>>);
            inst fn CreateTableList(currentTable: __il::Gc<crate::System::Data::DataTable>, tableList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataTable>>>);
            inst fn DeleteRow(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn DeserializeConstraints(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, serIndex: i32, allConstraints: bool);
            inst fn DeserializeDataTable(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, isSingleTable: bool, remotingFormat: crate::System::Data::SerializationFormat);
            inst fn DeserializeExpressionColumns(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, serIndex: i32);
            inst fn DeserializeTableData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, serIndex: i32);
            inst fn DeserializeTableSchema(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, isSingleTable: bool);
            inst fn DoRaiseNamespaceChange();
            inst fn EnableConstraints();
            inst fn EvaluateDependentExpressions_DataColumn0(column: __il::Gc<crate::System::Data::DataColumn>) = "EvaluateDependentExpressions";
            inst fn EvaluateDependentExpressions_List_1_DataRow_DataRowVersion_List_1_1(columns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>, row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion, cachedRows: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataRow>>>) = "EvaluateDependentExpressions";
            inst fn EvaluateExpressions_0() = "EvaluateExpressions";
            inst fn EvaluateExpressions_DataColumn2(column: __il::Gc<crate::System::Data::DataColumn>) = "EvaluateExpressions";
            inst fn EvaluateExpressions_DataRow_DataRowAction_List_1_1(row: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction, cachedRows: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataRow>>>) = "EvaluateExpressions";
            inst fn FindByIndex(ndx: __il::Gc<crate::System::Data::Index>, key: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn FindMergeTarget(row: __il::Gc<crate::System::Data::DataRow>, key: crate::System::Data::DataKey, ndx: __il::Gc<crate::System::Data::Index>) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn FindNestedParentRelations() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRelation>>>;
            inst fn FormatSortString(indexDesc: __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>) -> __il::Gc<__il::Il2CppString>;
            inst fn FreeRecord(record: __il::ByRefMut<i32>);
            static fn GetDataTableSchema(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            inst fn GetIndex_Il2CppArray1(indexDesc: __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>, recordStates: crate::System::Data::DataViewRowState, rowFilter: __il::Gc<crate::System::Data::IFilter>) -> __il::Gc<crate::System::Data::Index> = "GetIndex";
            inst fn GetIndex_Il2CppString0(sort: __il::Gc<__il::Il2CppString>, recordStates: crate::System::Data::DataViewRowState, rowFilter: __il::Gc<crate::System::Data::IFilter>) -> __il::Gc<crate::System::Data::Index> = "GetIndex";
            inst fn GetInheritedNamespace(visitedTables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataTable>>>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetListeners() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataViewListener>>>;
            virtual(14) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetPropertyDescriptorCollection(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            inst fn GetRowAndColumnErrors(rowIndex: i32, rowErrors: __il::Gc<crate::System::Collections::Hashtable>, colErrors: __il::Gc<crate::System::Collections::Hashtable>);
            virtual(18) fn GetRowType() -> __il::Gc<crate::System::Type>;
            virtual(31) fn GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn GetSpecialHashCode(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn IncrementalCloneTo(sourceTable: __il::Gc<crate::System::Data::DataTable>, targetTable: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn IndexOf(s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn InsertRecordToIndexes(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn InsertRow_i32_i32_0(row: __il::Gc<crate::System::Data::DataRow>, proposedID: i32, pos: i32) = "InsertRow";
            inst fn InsertRow_i64_2(row: __il::Gc<crate::System::Data::DataRow>, proposedID: i64) = "InsertRow";
            inst fn InsertRow_i64_i32__cordl_bool1(row: __il::Gc<crate::System::Data::DataRow>, proposedID: i64, pos: i32, fireEvent: bool) = "InsertRow";
            inst fn IsEmptyXml(reader: __il::Gc<crate::System::Xml::XmlReader>) -> bool;
            inst fn IsNamespaceInherited() -> bool;
            inst fn IsSuffix(s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MergeRow(row: __il::Gc<crate::System::Data::DataRow>, targetRow: __il::Gc<crate::System::Data::DataRow>, preserveChanges: bool, idxSearch: __il::Gc<crate::System::Data::Index>) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn Merge_DataTable0(table: __il::Gc<crate::System::Data::DataTable>) = "Merge";
            inst fn Merge__cordl_bool_MissingSchemaAction1(table: __il::Gc<crate::System::Data::DataTable>, preserveChanges: bool, missingSchemaAction: crate::System::Data::MissingSchemaAction) = "Merge";
            inst fn MoveToElement(reader: __il::Gc<crate::System::Xml::XmlReader>, depth: i32) -> bool;
            inst fn NewEmptyRow() -> __il::Gc<crate::System::Data::DataRow>;
            inst fn NewRecord_0() -> i32 = "NewRecord";
            inst fn NewRecord_i32_1(sourceRecord: i32) -> i32 = "NewRecord";
            inst fn NewRowArray(_cordl_size: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>>;
            inst fn NewRowCreated(row: __il::Gc<crate::System::Data::DataRow>);
            virtual(17) fn NewRowFromBuilder(builder: __il::Gc<crate::System::Data::DataRowBuilder>) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn NewRow_0() -> __il::Gc<crate::System::Data::DataRow> = "NewRow";
            inst fn NewRow_i32_1(record: i32) -> __il::Gc<crate::System::Data::DataRow> = "NewRow";
            inst fn NewUninitializedRecord() -> i32;
            inst fn NewUninitializedRow() -> __il::Gc<crate::System::Data::DataRow>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(tableName: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(20) fn OnColumnChanged(e: __il::Gc<crate::System::Data::DataColumnChangeEventArgs>);
            virtual(19) fn OnColumnChanging(e: __il::Gc<crate::System::Data::DataColumnChangeEventArgs>);
            virtual(21) fn OnPropertyChanging(pcevent: __il::Gc<crate::System::ComponentModel::PropertyChangedEventArgs>);
            virtual(22) fn OnRemoveColumn(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn OnRemoveColumnInternal(column: __il::Gc<crate::System::Data::DataColumn>);
            virtual(23) fn OnRowChanged_DataRowChangeEventArgs1(e: __il::Gc<crate::System::Data::DataRowChangeEventArgs>) = "OnRowChanged";
            inst fn OnRowChanged_DataRow_DataRowAction0(args: __il::Gc<crate::System::Data::DataRowChangeEventArgs>, eRow: __il::Gc<crate::System::Data::DataRow>, eAction: crate::System::Data::DataRowAction) -> __il::Gc<crate::System::Data::DataRowChangeEventArgs> = "OnRowChanged";
            virtual(24) fn OnRowChanging_DataRowChangeEventArgs1(e: __il::Gc<crate::System::Data::DataRowChangeEventArgs>) = "OnRowChanging";
            inst fn OnRowChanging_DataRow_DataRowAction0(args: __il::Gc<crate::System::Data::DataRowChangeEventArgs>, eRow: __il::Gc<crate::System::Data::DataRow>, eAction: crate::System::Data::DataRowAction) -> __il::Gc<crate::System::Data::DataRowChangeEventArgs> = "OnRowChanging";
            virtual(26) fn OnRowDeleted(e: __il::Gc<crate::System::Data::DataRowChangeEventArgs>);
            virtual(25) fn OnRowDeleting(e: __il::Gc<crate::System::Data::DataRowChangeEventArgs>);
            virtual(27) fn OnTableCleared(e: __il::Gc<crate::System::Data::DataTableClearEventArgs>);
            virtual(28) fn OnTableClearing(e: __il::Gc<crate::System::Data::DataTableClearEventArgs>);
            virtual(29) fn OnTableNewRow(e: __il::Gc<crate::System::Data::DataTableNewRowEventArgs>);
            inst fn ParseSortString(sortString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>;
            inst fn RaisePropertyChanging(name: __il::Gc<__il::Il2CppString>);
            inst fn RaiseRowChanged(args: __il::Gc<crate::System::Data::DataRowChangeEventArgs>, eRow: __il::Gc<crate::System::Data::DataRow>, eAction: crate::System::Data::DataRowAction) -> __il::Gc<crate::System::Data::DataRowChangeEventArgs>;
            inst fn RaiseRowChanging_DataRowChangeEventArgs_DataRow_DataRowAction0(args: __il::Gc<crate::System::Data::DataRowChangeEventArgs>, eRow: __il::Gc<crate::System::Data::DataRow>, eAction: crate::System::Data::DataRowAction) -> __il::Gc<crate::System::Data::DataRowChangeEventArgs> = "RaiseRowChanging";
            inst fn RaiseRowChanging__cordl_bool1(args: __il::Gc<crate::System::Data::DataRowChangeEventArgs>, eRow: __il::Gc<crate::System::Data::DataRow>, eAction: crate::System::Data::DataRowAction, fireEvent: bool) -> __il::Gc<crate::System::Data::DataRowChangeEventArgs> = "RaiseRowChanging";
            inst fn ReadEndElement(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn ReadXDRSchema(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn ReadXSDSchema(reader: __il::Gc<crate::System::Xml::XmlReader>, denyResolving: bool);
            inst fn ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>, mode: crate::System::Data::XmlReadMode, denyResolving: bool) -> crate::System::Data::XmlReadMode;
            inst fn ReadXmlDiffgram(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn ReadXmlSchema(reader: __il::Gc<crate::System::Xml::XmlReader>, denyResolving: bool);
            virtual(32) fn ReadXmlSerializable(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn RecordChanged_Il2CppArray_Il2CppArray1(oldIndex: __il::Gc<__il::Il2CppArray<i32>>, newIndex: __il::Gc<__il::Il2CppArray<i32>>) = "RecordChanged";
            inst fn RecordChanged_i32_0(record: i32) = "RecordChanged";
            inst fn RecordStateChanged_i32_DataViewRowState_DataViewRowState0(record: i32, oldState: crate::System::Data::DataViewRowState, newState: crate::System::Data::DataViewRowState) = "RecordStateChanged";
            inst fn RecordStateChanged_i32_DataViewRowState_DataViewRowState1(record1: i32, oldState1: crate::System::Data::DataViewRowState, newState1: crate::System::Data::DataViewRowState, record2: i32, oldState2: crate::System::Data::DataViewRowState, newState2: crate::System::Data::DataViewRowState) = "RecordStateChanged";
            inst fn RemoveDependentColumn(expressionColumn: __il::Gc<crate::System::Data::DataColumn>);
            inst fn RemoveRecordFromIndexes(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn RemoveRow(row: __il::Gc<crate::System::Data::DataRow>, check: bool);
            virtual(30) fn Reset();
            inst fn ResetConstraints();
            inst fn ResetIndexes();
            inst fn ResetInternalIndexes(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn RestoreConstraint(originalEnforceConstraint: bool);
            inst fn RestoreIndexEvents(forceReset: bool);
            inst fn RestoreShadowIndexes();
            inst fn RollbackRow(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn SerializeConstraints(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, serIndex: i32, allConstraints: bool);
            inst fn SerializeDataTable(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, isSingleTable: bool, remotingFormat: crate::System::Data::SerializationFormat);
            inst fn SerializeExpressionColumns(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, serIndex: i32);
            inst fn SerializeTableData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, serIndex: i32);
            inst fn SerializeTableSchema(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, isSingleTable: bool);
            inst fn SetCaseSensitiveValue(isCaseSensitive: bool, userSet: bool, resetIndexes: bool) -> bool;
            inst fn SetDataSet(dataSet: __il::Gc<crate::System::Data::DataSet>);
            inst fn SetKeyValues(key: crate::System::Data::DataKey, keyValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, record: i32);
            inst fn SetLocaleValue(culture: __il::Gc<crate::System::Globalization::CultureInfo>, userSet: bool, resetIndexes: bool) -> bool;
            inst fn SetMergeRecords(row: __il::Gc<crate::System::Data::DataRow>, newRecord: i32, oldRecord: i32, action: crate::System::Data::DataRowAction);
            inst fn SetNewRecord(row: __il::Gc<crate::System::Data::DataRow>, proposedRecord: i32, action: crate::System::Data::DataRowAction, isInMerge: bool, fireEvent: bool, suppressEnsurePropertyChanged: bool);
            inst fn SetNewRecordWorker(row: __il::Gc<crate::System::Data::DataRow>, proposedRecord: i32, action: crate::System::Data::DataRowAction, isInMerge: bool, suppressEnsurePropertyChanged: bool, position: i32, fireEvent: bool, deferredException: __il::ByRefMut<__il::Gc<crate::System::Exception>>);
            inst fn SetOldRecord(row: __il::Gc<crate::System::Data::DataRow>, proposedRecord: i32);
            inst fn SetShadowIndexes();
            inst fn ShadowIndexCopy();
            inst fn ShouldSerializeCaseSensitive() -> bool;
            inst fn ShouldSerializeLocale() -> bool;
            inst fn SilentlySetValue(dr: __il::Gc<crate::System::Data::DataRow>, dc: __il::Gc<crate::System::Data::DataColumn>, version: crate::System::Data::DataRowVersion, newValue: __il::Gc<__il::Il2CppObject>);
            inst fn SuspendIndexEvents();
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UpdatePropertyDescriptorCollectionCache();
            inst fn UpdatingCurrent(row: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction) -> bool;
            inst fn WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>, mode: crate::System::Data::XmlWriteMode, writeHierarchy: bool);
            inst fn WriteXmlSchema(writer: __il::Gc<crate::System::Xml::XmlWriter>, writeHierarchy: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(tableName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_AreIndexEventsSuspended() -> bool;
            inst fn get_CaseSensitive() -> bool;
            inst fn get_ChildRelations() -> __il::Gc<crate::System::Data::DataRelationCollection>;
            inst fn get_Columns() -> __il::Gc<crate::System::Data::DataColumnCollection>;
            inst fn get_CompareInfo() -> __il::Gc<crate::System::Globalization::CompareInfo>;
            inst fn get_Constraints() -> __il::Gc<crate::System::Data::ConstraintCollection>;
            inst fn get_DataSet() -> __il::Gc<crate::System::Data::DataSet>;
            inst fn get_DisplayExpressionInternal() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ElementColumnCount() -> i32;
            inst fn get_EncodedTableName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EnforceConstraints() -> bool;
            inst fn get_ExtendedProperties() -> __il::Gc<crate::System::Data::PropertyCollection>;
            inst fn get_FormatProvider() -> __il::Gc<crate::System::IFormatProvider>;
            inst fn get_IsTypedDataTable() -> bool;
            inst fn get_LiveIndexes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::Index>>>;
            inst fn get_Locale() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_MaxOccurs() -> crate::System::Decimal;
            inst fn get_MergingData() -> bool;
            inst fn get_MinOccurs() -> crate::System::Decimal;
            inst fn get_MinimumCapacity() -> i32;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NeedColumnChangeEvents() -> bool;
            inst fn get_NestedParentRelations() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRelation>>>;
            inst fn get_NestedParentsCount() -> i32;
            inst fn get_ObjectID() -> i32;
            inst fn get_ParentRelations() -> __il::Gc<crate::System::Data::DataRelationCollection>;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PrimaryKey() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn get_RecordCapacity() -> i32;
            inst fn get_RemotingFormat() -> crate::System::Data::SerializationFormat;
            inst fn get_RowDiffId() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn get_Rows() -> __il::Gc<crate::System::Data::DataRowCollection>;
            inst fn get_SchemaLoading() -> bool;
            inst fn get_SelfNested() -> bool;
            virtual(7) fn get_Site() -> __il::Gc<crate::System::ComponentModel::ISite>;
            inst fn get_SuspendEnforceConstraints() -> bool;
            inst fn get_TableName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TypeName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_UKColumnPositionForInference() -> i32;
            inst fn get_XmlText() -> __il::Gc<crate::System::Data::DataColumn>;
            inst fn set_CaseSensitive(value: bool);
            inst fn set_ElementColumnCount(value: i32);
            inst fn set_EnforceConstraints(value: bool);
            inst fn set_Locale(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_MaxOccurs(value: crate::System::Decimal);
            inst fn set_MergingData(value: bool);
            inst fn set_MinOccurs(value: crate::System::Decimal);
            inst fn set_MinimumCapacity(value: i32);
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            inst fn set_PrimaryKey(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>);
            inst fn set_RemotingFormat(value: crate::System::Data::SerializationFormat);
            inst fn set_SuspendEnforceConstraints(value: bool);
            inst fn set_TableName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_TypeName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn set_UKColumnPositionForInference(value: i32);
            inst fn set_XmlText(value: __il::Gc<crate::System::Data::DataColumn>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+DataTable+DSRowDiffIdUsageSection")]
cordl_type! {
    #[il2cpp("System.Data", "DataTable/DSRowDiffIdUsageSection", feature = "System+Data+DataTable+DSRowDiffIdUsageSection")]
    struct DataTable_DSRowDiffIdUsageSection {
        fields {
            pub _targetDS: __il::Gc<crate::System::Data::DataSet>,
        }
        methods {
            inst fn Prepare(ds: __il::Gc<crate::System::Data::DataSet>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+DataTable+RowDiffIdUsageSection")]
cordl_type! {
    #[il2cpp("System.Data", "DataTable/RowDiffIdUsageSection", feature = "System+Data+DataTable+RowDiffIdUsageSection")]
    struct DataTable_RowDiffIdUsageSection {
        fields {
            pub _targetTable: __il::Gc<crate::System::Data::DataTable>,
        }
        methods {
            inst fn Prepare(table: __il::Gc<crate::System::Data::DataTable>);
        }
    }
}
