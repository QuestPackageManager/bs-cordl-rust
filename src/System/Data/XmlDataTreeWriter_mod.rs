use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XmlDataTreeWriter")]
cordl_type! {
    #[il2cpp("System.Data", "XmlDataTreeWriter", feature = "System+Data+XmlDataTreeWriter")]
    class XmlDataTreeWriter: __il::Il2CppObject {
        fields {
            pub _xmlw: __il::Gc<crate::System::Xml::XmlWriter>,
            pub _ds: __il::Gc<crate::System::Data::DataSet>,
            pub _dt: __il::Gc<crate::System::Data::DataTable>,
            pub _dTables: __il::Gc<crate::System::Collections::ArrayList>,
            pub _topLevelTables: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataTable>>>,
            pub _fFromTable: bool,
            pub _isDiffgram: bool,
            pub _rowsOrder: __il::Gc<crate::System::Collections::Hashtable>,
            pub _writeHierarchy: bool,
        }
        methods {
            inst fn CreateTablesHierarchy(dt: __il::Gc<crate::System::Data::DataTable>);
            inst fn CreateToplevelTables() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataTable>>>;
            inst fn GetNestedChildRelations(row: __il::Gc<crate::System::Data::DataRow>) -> __il::Gc<crate::System::Collections::ArrayList>;
            ctor fn New_DataSet0(ds: __il::Gc<crate::System::Data::DataSet>);
            ctor fn New_DataTable__cordl_bool1(dt: __il::Gc<crate::System::Data::DataTable>, writeHierarchy: bool);
            static fn PreserveSpace(value: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn RowHasErrors(row: __il::Gc<crate::System::Data::DataRow>) -> bool;
            inst fn Save(xw: __il::Gc<crate::System::Xml::XmlWriter>, writeSchema: bool);
            inst fn SaveDiffgramData(xw: __il::Gc<crate::System::Xml::XmlWriter>, rowsOrder: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn XmlDataRowWriter(row: __il::Gc<crate::System::Data::DataRow>, encodedTableName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_DataSet0(ds: __il::Gc<crate::System::Data::DataSet>) = ".ctor";
            inst fn _ctor_DataTable__cordl_bool1(dt: __il::Gc<crate::System::Data::DataTable>, writeHierarchy: bool) = ".ctor";
        }
    }
}
