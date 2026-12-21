use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XmlDataLoader")]
cordl_type! {
    #[il2cpp("System.Data", "XmlDataLoader", feature = "System+Data+XmlDataLoader")]
    class XmlDataLoader: __il::Il2CppObject {
        fields {
            pub _dataSet: __il::Gc<crate::System::Data::DataSet>,
            pub _nodeToSchemaMap: __il::Gc<crate::System::Data::XmlToDatasetMap>,
            pub _nodeToRowMap: __il::Gc<crate::System::Collections::Hashtable>,
            pub _childRowsStack: __il::Gc<crate::System::Collections::Stack>,
            pub _htableExcludedNS: __il::Gc<crate::System::Collections::Hashtable>,
            pub _fIsXdr: bool,
            pub _isDiffgram: bool,
            pub _topMostNode: __il::Gc<crate::System::Xml::XmlElement>,
            pub _ignoreSchema: bool,
            pub _dataTable: __il::Gc<crate::System::Data::DataTable>,
            pub _isTableLevel: bool,
            pub _fromInference: bool,
            pub _dataReader: __il::Gc<crate::System::Xml::XmlReader>,
            pub _XSD_XMLNS_NS: __il::Gc<__il::Il2CppObject>,
            pub _XDR_SCHEMA: __il::Gc<__il::Il2CppObject>,
            pub _XDRNS: __il::Gc<__il::Il2CppObject>,
            pub _SQL_SYNC: __il::Gc<__il::Il2CppObject>,
            pub _UPDGNS: __il::Gc<__il::Il2CppObject>,
            pub _XSD_SCHEMA: __il::Gc<__il::Il2CppObject>,
            pub _XSDNS: __il::Gc<__il::Il2CppObject>,
            pub _DFFNS: __il::Gc<__il::Il2CppObject>,
            pub _MSDNS: __il::Gc<__il::Il2CppObject>,
            pub _DIFFID: __il::Gc<__il::Il2CppObject>,
            pub _HASCHANGES: __il::Gc<__il::Il2CppObject>,
            pub _ROWORDER: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn AttachRows(parentRow: __il::Gc<crate::System::Data::DataRow>, parentElement: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn CountNonNSAttributes(node: __il::Gc<crate::System::Xml::XmlNode>) -> i32;
            inst fn FColumnElement(e: __il::Gc<crate::System::Xml::XmlElement>) -> bool;
            inst fn FExcludedNamespace(ns: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn FIgnoreNamespace_XmlNode0(node: __il::Gc<crate::System::Xml::XmlNode>) -> bool = "FIgnoreNamespace";
            inst fn FIgnoreNamespace_XmlReader1(node: __il::Gc<crate::System::Xml::XmlReader>) -> bool = "FIgnoreNamespace";
            inst fn GetInitialTextFromNodes(n: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlNode>>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetRowFromElement(e: __il::Gc<crate::System::Xml::XmlElement>) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn GetTextOnlyColumn(row: __il::Gc<crate::System::Data::DataRow>) -> __il::Gc<crate::System::Data::DataColumn>;
            inst fn GetValueForTextOnlyColums(n: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<__il::Il2CppString>;
            inst fn InitNameTable();
            inst fn IsTextLikeNode(n: crate::System::Xml::XmlNodeType) -> bool;
            inst fn IsTextOnly(c: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            inst fn LoadColumn(column: __il::Gc<crate::System::Data::DataColumn>, foundColumns: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn LoadData_XmlDocument0(xdoc: __il::Gc<crate::System::Xml::XmlDocument>) = "LoadData";
            inst fn LoadData_XmlReader1(reader: __il::Gc<crate::System::Xml::XmlReader>) = "LoadData";
            inst fn LoadRowData(row: __il::Gc<crate::System::Data::DataRow>, rowElement: __il::Gc<crate::System::Xml::XmlElement>);
            inst fn LoadRows(parentRow: __il::Gc<crate::System::Data::DataRow>, parentElement: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn LoadTable(table: __il::Gc<crate::System::Data::DataTable>, isNested: bool);
            inst fn LoadTopMostTable(table: __il::Gc<crate::System::Data::DataTable>);
            ctor fn New_DataSet_XmlElement__cordl_bool1(dataset: __il::Gc<crate::System::Data::DataSet>, IsXdr: bool, topNode: __il::Gc<crate::System::Xml::XmlElement>, ignoreSchema: bool);
            ctor fn New_DataSet__cordl_bool0(dataset: __il::Gc<crate::System::Data::DataSet>, IsXdr: bool, ignoreSchema: bool);
            ctor fn New_DataTable_XmlElement__cordl_bool3(datatable: __il::Gc<crate::System::Data::DataTable>, IsXdr: bool, topNode: __il::Gc<crate::System::Xml::XmlElement>, ignoreSchema: bool);
            ctor fn New_DataTable__cordl_bool2(datatable: __il::Gc<crate::System::Data::DataTable>, IsXdr: bool, ignoreSchema: bool);
            inst fn ProcessXsdSchema() -> bool;
            inst fn SetRowValueFromXmlText(row: __il::Gc<crate::System::Data::DataRow>, col: __il::Gc<crate::System::Data::DataColumn>, xmlText: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_DataSet_XmlElement__cordl_bool1(dataset: __il::Gc<crate::System::Data::DataSet>, IsXdr: bool, topNode: __il::Gc<crate::System::Xml::XmlElement>, ignoreSchema: bool) = ".ctor";
            inst fn _ctor_DataSet__cordl_bool0(dataset: __il::Gc<crate::System::Data::DataSet>, IsXdr: bool, ignoreSchema: bool) = ".ctor";
            inst fn _ctor_DataTable_XmlElement__cordl_bool3(datatable: __il::Gc<crate::System::Data::DataTable>, IsXdr: bool, topNode: __il::Gc<crate::System::Xml::XmlElement>, ignoreSchema: bool) = ".ctor";
            inst fn _ctor_DataTable__cordl_bool2(datatable: __il::Gc<crate::System::Data::DataTable>, IsXdr: bool, ignoreSchema: bool) = ".ctor";
            inst fn get_FromInference() -> bool;
            inst fn set_FromInference(value: bool);
        }
    }
}
