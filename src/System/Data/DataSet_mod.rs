use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataSet")]
cordl_type! {
    #[il2cpp("System.Data", "DataSet", feature = "System+Data+DataSet")]
    class DataSet: crate::System::ComponentModel::MarshalByValueComponent {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub _defaultViewManager: __il::Gc<crate::System::Data::DataViewManager>,
            pub _tableCollection: __il::Gc<crate::System::Data::DataTableCollection>,
            pub _relationCollection: __il::Gc<crate::System::Data::DataRelationCollection>,
            pub _extendedProperties: __il::Gc<crate::System::Data::PropertyCollection>,
            pub _dataSetName: __il::Gc<__il::Il2CppString>,
            pub _datasetPrefix: __il::Gc<__il::Il2CppString>,
            pub _namespaceURI: __il::Gc<__il::Il2CppString>,
            pub _enforceConstraints: bool,
            pub _caseSensitive: bool,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub _cultureUserSet: bool,
            pub _fInReadXml: bool,
            pub _fInLoadDiffgram: bool,
            pub _fTopLevelTable: bool,
            pub _fInitInProgress: bool,
            pub _fEnableCascading: bool,
            pub _fIsSchemaLoading: bool,
            pub _mainTableName: __il::Gc<__il::Il2CppString>,
            pub _remotingFormat: crate::System::Data::SerializationFormat,
            pub _defaultViewManagerLock: __il::Gc<__il::Il2CppObject>,
            pub _objectID: i32,
            pub _useDataSetSchemaOnly: bool,
            pub _udtIsWrapped: bool,
            pub PropertyChanging: __il::Gc<crate::System::ComponentModel::PropertyChangedEventHandler>,
            pub MergeFailed: __il::Gc<crate::System::Data::MergeFailedEventHandler>,
            pub DataRowCreated: __il::Gc<crate::System::Data::DataRowCreatedEventHandler>,
            pub ClearFunctionCalled: __il::Gc<crate::System::Data::DataSetClearEventhandler>,
        }
        methods {
            inst fn Clear();
            virtual(17) fn Clone() -> __il::Gc<crate::System::Data::DataSet>;
            inst fn DeserializeDataSet(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, remotingFormat: crate::System::Data::SerializationFormat, schemaSerializationMode: crate::System::Data::SchemaSerializationMode);
            inst fn DeserializeDataSetData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, remotingFormat: crate::System::Data::SerializationFormat);
            inst fn DeserializeDataSetProperties(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn DeserializeDataSetSchema(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, remotingFormat: crate::System::Data::SerializationFormat, schemaSerializationMode: crate::System::Data::SchemaSerializationMode);
            inst fn DeserializeRelations(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn EnableConstraints();
            inst fn EstimatedXmlStringSize() -> i32;
            inst fn FailedEnableConstraints();
            inst fn FindTable(baseTable: __il::Gc<crate::System::Data::DataTable>, props: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::PropertyDescriptor>>>, propStart: i32) -> __il::Gc<crate::System::Data::DataTable>;
            static fn GetDataSetSchema(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            virtual(15) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetRemotingDiffGram(table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetXmlSchemaForRemoting(table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<__il::Il2CppString>;
            inst fn InferSchema(xdoc: __il::Gc<crate::System::Xml::XmlDocument>, excludedNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, mode: crate::System::Data::XmlReadMode);
            virtual(16) fn InitializeDerivedDataSet();
            inst fn IsEmpty() -> bool;
            inst fn Merge_DataSet0(dataSet: __il::Gc<crate::System::Data::DataSet>) = "Merge";
            inst fn Merge__cordl_bool_MissingSchemaAction1(dataSet: __il::Gc<crate::System::Data::DataSet>, preserveChanges: bool, missingSchemaAction: crate::System::Data::MissingSchemaAction) = "Merge";
            static fn MoveToElement_XmlReader1(reader: __il::Gc<crate::System::Xml::XmlReader>) = "MoveToElement";
            inst fn MoveToElement_i32_0(reader: __il::Gc<crate::System::Xml::XmlReader>, depth: i32) -> bool = "MoveToElement";
            ctor fn New_0();
            ctor fn New_Il2CppString1(dataSetName: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_SerializationInfo_StreamingContext__cordl_bool3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, ConstructSchema: bool);
            inst fn OnClearFunctionCalled(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn OnDataRowCreated(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn OnMergeFailed(mfevent: __il::Gc<crate::System::Data::MergeFailedEventArgs>);
            virtual(18) fn OnPropertyChanging(pcevent: __il::Gc<crate::System::ComponentModel::PropertyChangedEventArgs>);
            virtual(20) fn OnRemoveRelation(relation: __il::Gc<crate::System::Data::DataRelation>);
            inst fn OnRemoveRelationHack(relation: __il::Gc<crate::System::Data::DataRelation>);
            virtual(19) fn OnRemoveTable(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn OnRemovedTable(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn RaiseMergeFailed(table: __il::Gc<crate::System::Data::DataTable>, conflict: __il::Gc<__il::Il2CppString>, missingSchemaAction: crate::System::Data::MissingSchemaAction);
            inst fn RaisePropertyChanging(name: __il::Gc<__il::Il2CppString>);
            inst fn ReadEndElement(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn ReadXDRSchema(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn ReadXSDSchema(reader: __il::Gc<crate::System::Xml::XmlReader>, denyResolving: bool);
            inst fn ReadXmlDiffgram(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn ReadXmlSchema_XmlReader0(reader: __il::Gc<crate::System::Xml::XmlReader>) = "ReadXmlSchema";
            inst fn ReadXmlSchema__cordl_bool1(reader: __il::Gc<crate::System::Xml::XmlReader>, denyResolving: bool) = "ReadXmlSchema";
            virtual(22) fn ReadXmlSerializable(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn ReadXml_XmlReadMode2(reader: __il::Gc<crate::System::Xml::XmlReader>, mode: crate::System::Data::XmlReadMode) -> crate::System::Data::XmlReadMode = "ReadXml";
            inst fn ReadXml_XmlReadMode__cordl_bool3(reader: __il::Gc<crate::System::Xml::XmlReader>, mode: crate::System::Data::XmlReadMode, denyResolving: bool) -> crate::System::Data::XmlReadMode = "ReadXml";
            inst fn ReadXml_XmlReader0(reader: __il::Gc<crate::System::Xml::XmlReader>) -> crate::System::Data::XmlReadMode = "ReadXml";
            inst fn ReadXml__cordl_bool1(reader: __il::Gc<crate::System::Xml::XmlReader>, denyResolving: bool) -> crate::System::Data::XmlReadMode = "ReadXml";
            virtual(21) fn Reset();
            inst fn RestoreEnforceConstraints(value: bool);
            inst fn SerializeDataSet(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, remotingFormat: crate::System::Data::SerializationFormat);
            inst fn SerializeDataSetProperties(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SerializeRelations(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetLocaleValue(value: __il::Gc<crate::System::Globalization::CultureInfo>, userSet: bool);
            inst fn ShouldSerializeLocale() -> bool;
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            inst fn TopLevelTables_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataTable>>> = "TopLevelTables";
            inst fn TopLevelTables__cordl_bool1(forSchema: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataTable>>> = "TopLevelTables";
            inst fn ValidateCaseConstraint() -> bool;
            inst fn ValidateLocaleConstraint() -> bool;
            inst fn WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>, mode: crate::System::Data::XmlWriteMode);
            inst fn WriteXmlSchema(writer: __il::Gc<crate::System::Xml::XmlWriter>, schemaFormat: crate::System::Data::SchemaFormat, multipleTargetConverter: __il::Gc<crate::System::Converter_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppString>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(dataSetName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext__cordl_bool3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, ConstructSchema: bool) = ".ctor";
            inst fn get_CaseSensitive() -> bool;
            inst fn get_DataSetName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EnforceConstraints() -> bool;
            inst fn get_ExtendedProperties() -> __il::Gc<crate::System::Data::PropertyCollection>;
            inst fn get_Locale() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_MainTableName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ObjectID() -> i32;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Relations() -> __il::Gc<crate::System::Data::DataRelationCollection>;
            inst fn get_RemotingFormat() -> crate::System::Data::SerializationFormat;
            virtual(14) fn get_SchemaSerializationMode() -> crate::System::Data::SchemaSerializationMode;
            virtual(7) fn get_Site() -> __il::Gc<crate::System::ComponentModel::ISite>;
            inst fn get_Tables() -> __il::Gc<crate::System::Data::DataTableCollection>;
            inst fn set_CaseSensitive(value: bool);
            inst fn set_DataSetName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_EnforceConstraints(value: bool);
            inst fn set_Locale(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_MainTableName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RemotingFormat(value: crate::System::Data::SerializationFormat);
        }
    }
}
