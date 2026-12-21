use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XmlToDatasetMap")]
cordl_type! {
    #[il2cpp("System.Data", "XmlToDatasetMap", feature = "System+Data+XmlToDatasetMap")]
    class XmlToDatasetMap: __il::Il2CppObject {
        fields {
            pub _tableSchemaMap: __il::Gc<crate::System::Data::XmlToDatasetMap_XmlNodeIdHashtable>,
            pub _lastTableSchemaInfo: __il::Gc<crate::System::Data::XmlToDatasetMap_TableSchemaInfo>,
        }
        types {
            #[cfg(feature = "System+Data+XmlToDatasetMap+TableSchemaInfo")]
            pub TableSchemaInfo = crate::System::Data::XmlToDatasetMap_TableSchemaInfo;
            #[cfg(feature = "System+Data+XmlToDatasetMap+XmlNodeIdHashtable")]
            pub XmlNodeIdHashtable = crate::System::Data::XmlToDatasetMap_XmlNodeIdHashtable;
            #[cfg(feature = "System+Data+XmlToDatasetMap+XmlNodeIdentety")]
            pub XmlNodeIdentety = crate::System::Data::XmlToDatasetMap_XmlNodeIdentety;
        }
        methods {
            inst fn AddColumnSchema_DataColumn_XmlNameTable0(col: __il::Gc<crate::System::Data::DataColumn>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, columns: __il::Gc<crate::System::Data::XmlToDatasetMap_XmlNodeIdHashtable>) -> bool = "AddColumnSchema";
            inst fn AddColumnSchema_XmlNameTable_DataColumn1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, col: __il::Gc<crate::System::Data::DataColumn>, columns: __il::Gc<crate::System::Data::XmlToDatasetMap_XmlNodeIdHashtable>) -> bool = "AddColumnSchema";
            inst fn AddTableSchema_DataTable_XmlNameTable0(table: __il::Gc<crate::System::Data::DataTable>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<crate::System::Data::XmlToDatasetMap_TableSchemaInfo> = "AddTableSchema";
            inst fn AddTableSchema_XmlNameTable_DataTable1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::Data::XmlToDatasetMap_TableSchemaInfo> = "AddTableSchema";
            inst fn BuildIdentityMap_DataSet_XmlNameTable0(dataSet: __il::Gc<crate::System::Data::DataSet>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) = "BuildIdentityMap";
            inst fn BuildIdentityMap_DataTable_XmlNameTable2(dataTable: __il::Gc<crate::System::Data::DataTable>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) = "BuildIdentityMap";
            inst fn BuildIdentityMap_XmlNameTable_DataSet1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, dataSet: __il::Gc<crate::System::Data::DataSet>) = "BuildIdentityMap";
            inst fn BuildIdentityMap_XmlNameTable_DataTable3(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, dataTable: __il::Gc<crate::System::Data::DataTable>) = "BuildIdentityMap";
            inst fn GetColumnSchema_DataTable_XmlReader__cordl_bool1(table: __il::Gc<crate::System::Data::DataTable>, dataReader: __il::Gc<crate::System::Xml::XmlReader>, fIgnoreNamespace: bool) -> __il::Gc<__il::Il2CppObject> = "GetColumnSchema";
            inst fn GetColumnSchema_XmlNode__cordl_bool0(node: __il::Gc<crate::System::Xml::XmlNode>, fIgnoreNamespace: bool) -> __il::Gc<__il::Il2CppObject> = "GetColumnSchema";
            inst fn GetSchemaForNode(node: __il::Gc<crate::System::Xml::XmlNode>, fIgnoreNamespace: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetSelfAndDescendants(dt: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn GetTableForNode(node: __il::Gc<crate::System::Xml::XmlReader>, fIgnoreNamespace: bool) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn HandleSpecialColumn(col: __il::Gc<crate::System::Data::DataColumn>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, columns: __il::Gc<crate::System::Data::XmlToDatasetMap_XmlNodeIdHashtable>);
            static fn IsMappedColumn(c: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            ctor fn New_DataSet_XmlNameTable0(dataSet: __il::Gc<crate::System::Data::DataSet>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>);
            ctor fn New_DataTable_XmlNameTable2(dataTable: __il::Gc<crate::System::Data::DataTable>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>);
            ctor fn New_XmlNameTable_DataSet1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, dataSet: __il::Gc<crate::System::Data::DataSet>);
            ctor fn New_XmlNameTable_DataTable3(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, dataTable: __il::Gc<crate::System::Data::DataTable>);
            inst fn _ctor_DataSet_XmlNameTable0(dataSet: __il::Gc<crate::System::Data::DataSet>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn _ctor_DataTable_XmlNameTable2(dataTable: __il::Gc<crate::System::Data::DataTable>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn _ctor_XmlNameTable_DataSet1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, dataSet: __il::Gc<crate::System::Data::DataSet>) = ".ctor";
            inst fn _ctor_XmlNameTable_DataTable3(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, dataTable: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+XmlToDatasetMap+TableSchemaInfo")]
cordl_type! {
    #[il2cpp("System.Data", "XmlToDatasetMap/TableSchemaInfo", feature = "System+Data+XmlToDatasetMap+TableSchemaInfo")]
    class XmlToDatasetMap_TableSchemaInfo: __il::Il2CppObject {
        fields {
            pub TableSchema: __il::Gc<crate::System::Data::DataTable>,
            pub ColumnsSchemaMap: __il::Gc<crate::System::Data::XmlToDatasetMap_XmlNodeIdHashtable>,
        }
        methods {
            ctor fn New(tableSchema: __il::Gc<crate::System::Data::DataTable>);
            inst fn _ctor(tableSchema: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+XmlToDatasetMap+XmlNodeIdHashtable")]
cordl_type! {
    #[il2cpp("System.Data", "XmlToDatasetMap/XmlNodeIdHashtable", feature = "System+Data+XmlToDatasetMap+XmlNodeIdHashtable")]
    class XmlToDatasetMap_XmlNodeIdHashtable: crate::System::Collections::Hashtable {
        fields {
            pub _id: __il::Gc<crate::System::Data::XmlToDatasetMap_XmlNodeIdentety>,
        }
        methods {
            ctor fn New(capacity: i32);
            inst fn _ctor(capacity: i32) = ".ctor";
            inst fn get_Item_DataTable2(table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<__il::Il2CppObject> = "get_Item";
            inst fn get_Item_Il2CppString3(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "get_Item";
            inst fn get_Item_XmlNode0(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<__il::Il2CppObject> = "get_Item";
            inst fn get_Item_XmlReader1(dataReader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<__il::Il2CppObject> = "get_Item";
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+XmlToDatasetMap+XmlNodeIdentety")]
cordl_type! {
    #[il2cpp("System.Data", "XmlToDatasetMap/XmlNodeIdentety", feature = "System+Data+XmlToDatasetMap+XmlNodeIdentety")]
    class XmlToDatasetMap_XmlNodeIdentety: __il::Il2CppObject {
        fields {
            pub LocalName: __il::Gc<__il::Il2CppString>,
            pub NamespaceURI: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
