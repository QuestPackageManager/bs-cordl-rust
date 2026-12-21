use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataColumn")]
cordl_type! {
    #[il2cpp("System.Data", "DataColumn", feature = "System+Data+DataColumn")]
    class DataColumn: crate::System::ComponentModel::MarshalByValueComponent {
        fields {
            pub _allowNull: bool,
            pub _caption: __il::Gc<__il::Il2CppString>,
            pub _columnName: __il::Gc<__il::Il2CppString>,
            pub _dataType: __il::Gc<crate::System::Type>,
            pub _storageType: crate::System::Data::Common::StorageType,
            pub _defaultValue: __il::Gc<__il::Il2CppObject>,
            pub _dateTimeMode: crate::System::Data::DataSetDateTime,
            pub _expression: __il::Gc<crate::System::Data::DataExpression>,
            pub _maxLength: i32,
            pub _ordinal: i32,
            pub _readOnly: bool,
            pub _sortIndex: __il::Gc<crate::System::Data::Index>,
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _unique: bool,
            pub _columnMapping: crate::System::Data::MappingType,
            pub _hashCode: i32,
            pub _errors: i32,
            pub _isSqlType: bool,
            pub _implementsINullable: bool,
            pub _implementsIChangeTracking: bool,
            pub _implementsIRevertibleChangeTracking: bool,
            pub _implementsIXMLSerializable: bool,
            pub _defaultValueIsNull: bool,
            pub _dependentColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>,
            pub _extendedProperties: __il::Gc<crate::System::Data::PropertyCollection>,
            pub _storage: __il::Gc<crate::System::Data::Common::DataStorage>,
            pub _autoInc: __il::Gc<crate::System::Data::AutoIncrementValue>,
            pub _columnUri: __il::Gc<__il::Il2CppString>,
            pub _columnPrefix: __il::Gc<__il::Il2CppString>,
            pub _encodedColumnName: __il::Gc<__il::Il2CppString>,
            pub _simpleType: __il::Gc<crate::System::Data::SimpleType>,
            pub _objectID: i32,
            pub _XmlDataType_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub PropertyChanging: __il::Gc<crate::System::ComponentModel::PropertyChangedEventHandler>,
        }
        methods {
            inst fn AddDependentColumn(expressionColumn: __il::Gc<crate::System::Data::DataColumn>);
            inst fn CheckColumnConstraint(row: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction);
            inst fn CheckMaxLength_0() -> bool = "CheckMaxLength";
            inst fn CheckMaxLength_DataRow1(dr: __il::Gc<crate::System::Data::DataRow>) = "CheckMaxLength";
            inst fn CheckNotAllowNull();
            inst fn CheckNullable(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn CheckUnique();
            inst fn Clone() -> __il::Gc<crate::System::Data::DataColumn>;
            inst fn Compare(record1: i32, record2: i32) -> i32;
            inst fn CompareValueTo__cordl_bool0(record1: i32, value: __il::Gc<__il::Il2CppObject>, checkType: bool) -> bool = "CompareValueTo";
            inst fn CompareValueTo_i32_Il2CppObject1(record1: i32, value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareValueTo";
            inst fn ConvertObjectToXml_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ConvertObjectToXml";
            inst fn ConvertObjectToXml_XmlWriter_XmlRootAttribute1(value: __il::Gc<__il::Il2CppObject>, xmlWriter: __il::Gc<crate::System::Xml::XmlWriter>, xmlAttrib: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) = "ConvertObjectToXml";
            inst fn ConvertValue(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ConvertXmlToObject_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "ConvertXmlToObject";
            inst fn ConvertXmlToObject_XmlReader_XmlRootAttribute1(xmlReader: __il::Gc<crate::System::Xml::XmlReader>, xmlAttrib: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) -> __il::Gc<__il::Il2CppObject> = "ConvertXmlToObject";
            inst fn Copy(srcRecordNo: i32, dstRecordNo: i32);
            inst fn CopyValueIntoStore(record: i32, store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>, storeIndex: i32);
            inst fn FreeRecord(record: i32);
            inst fn GetAggregateValue(records: __il::Gc<__il::Il2CppArray<i32>>, kind: crate::System::Data::AggregateType) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetColumnValueAsString(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppString>;
            inst fn GetDataRow(index: i32) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn GetEmptyColumnStore(recordCount: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetStringLength(record: i32) -> i32;
            inst fn HandleDependentColumnList(oldExpression: __il::Gc<crate::System::Data::DataExpression>, newExpression: __il::Gc<crate::System::Data::DataExpression>);
            inst fn Init(record: i32);
            inst fn InitializeRecord(record: i32);
            inst fn InsureStorage();
            inst fn InternalUnique(value: bool);
            static fn IsAutoIncrementType(dataType: __il::Gc<crate::System::Type>) -> bool;
            inst fn IsInRelation() -> bool;
            inst fn IsMaxLengthViolated() -> bool;
            inst fn IsNotAllowDBNullViolated() -> bool;
            inst fn IsValueCustomTypeInstance(value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_Type1(columnName: __il::Gc<__il::Il2CppString>, dataType: __il::Gc<crate::System::Type>);
            ctor fn New_Il2CppString_Type_Il2CppString_MappingType2(columnName: __il::Gc<__il::Il2CppString>, dataType: __il::Gc<crate::System::Type>, expr: __il::Gc<__il::Il2CppString>, _cordl_type: crate::System::Data::MappingType);
            virtual(12) fn OnPropertyChanging(pcevent: __il::Gc<crate::System::ComponentModel::PropertyChangedEventArgs>);
            inst fn OnSetDataSet();
            inst fn RaisePropertyChanging(name: __il::Gc<__il::Il2CppString>);
            inst fn RemoveDependentColumn(expressionColumn: __il::Gc<crate::System::Data::DataColumn>);
            inst fn SetCapacity(capacity: i32);
            inst fn SetMaxLengthSimpleType();
            inst fn SetOrdinalInternal(ordinal: i32);
            inst fn SetStorage(store: __il::Gc<__il::Il2CppObject>, nullbits: __il::Gc<crate::System::Collections::BitArray>);
            inst fn SetTable(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn SetValue(record: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UpdateColumnType(_cordl_type: __il::Gc<crate::System::Type>, typeCode: crate::System::Data::Common::StorageType);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Type1(columnName: __il::Gc<__il::Il2CppString>, dataType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_Il2CppString_Type_Il2CppString_MappingType2(columnName: __il::Gc<__il::Il2CppString>, dataType: __il::Gc<crate::System::Type>, expr: __il::Gc<__il::Il2CppString>, _cordl_type: crate::System::Data::MappingType) = ".ctor";
            inst fn get_AllowDBNull() -> bool;
            inst fn get_AutoInc() -> __il::Gc<crate::System::Data::AutoIncrementValue>;
            inst fn get_AutoIncrement() -> bool;
            inst fn get_AutoIncrementCurrent() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_AutoIncrementSeed() -> i64;
            inst fn get_AutoIncrementStep() -> i64;
            inst fn get_Caption() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ColumnMapping() -> crate::System::Data::MappingType;
            inst fn get_ColumnName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Computed() -> bool;
            inst fn get_DataExpression() -> __il::Gc<crate::System::Data::DataExpression>;
            inst fn get_DataType() -> __il::Gc<crate::System::Type>;
            inst fn get_DateTimeMode() -> crate::System::Data::DataSetDateTime;
            inst fn get_DefaultValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_DefaultValueIsNull() -> bool;
            inst fn get_EncodedColumnName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Expression() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ExtendedProperties() -> __il::Gc<crate::System::Data::PropertyCollection>;
            inst fn get_FormatProvider() -> __il::Gc<crate::System::IFormatProvider>;
            inst fn get_HasData() -> bool;
            inst fn get_ImplementsIChangeTracking() -> bool;
            inst fn get_ImplementsINullable() -> bool;
            inst fn get_ImplementsIRevertibleChangeTracking() -> bool;
            inst fn get_ImplementsIXMLSerializable() -> bool;
            inst fn get_IsCustomType() -> bool;
            inst fn get_IsSqlType() -> bool;
            inst fn get_IsValueType() -> bool;
            inst fn get_Item(record: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Locale() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_MaxLength() -> i32;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ObjectID() -> i32;
            inst fn get_Ordinal() -> i32;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ReadOnly() -> bool;
            inst fn get_SimpleType() -> __il::Gc<crate::System::Data::SimpleType>;
            inst fn get_SortIndex() -> __il::Gc<crate::System::Data::Index>;
            inst fn get_Table() -> __il::Gc<crate::System::Data::DataTable>;
            inst fn get_Unique() -> bool;
            inst fn get_XmlDataType() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AllowDBNull(value: bool);
            inst fn set_AutoIncrement(value: bool);
            inst fn set_AutoIncrementCurrent(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_AutoIncrementSeed(value: i64);
            inst fn set_AutoIncrementStep(value: i64);
            inst fn set_Caption(value: __il::Gc<__il::Il2CppString>);
            virtual(11) fn set_ColumnMapping(value: crate::System::Data::MappingType);
            inst fn set_ColumnName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DataType(value: __il::Gc<crate::System::Type>);
            inst fn set_DateTimeMode(value: crate::System::Data::DataSetDateTime);
            inst fn set_DefaultValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Expression(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Item(record: i32, value: __il::Gc<__il::Il2CppObject>);
            inst fn set_MaxLength(value: i32);
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ReadOnly(value: bool);
            inst fn set_SimpleType(value: __il::Gc<crate::System::Data::SimpleType>);
            inst fn set_Unique(value: bool);
            inst fn set_XmlDataType(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
