use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+NewDiffgramGen")]
cordl_type! {
    #[il2cpp("System.Data", "NewDiffgramGen", feature = "System+Data+NewDiffgramGen")]
    class NewDiffgramGen: __il::Il2CppObject {
        fields {
            pub _doc: __il::Gc<crate::System::Xml::XmlDocument>,
            pub _ds: __il::Gc<crate::System::Data::DataSet>,
            pub _dt: __il::Gc<crate::System::Data::DataTable>,
            pub _xmlw: __il::Gc<crate::System::Xml::XmlWriter>,
            pub _fBefore: bool,
            pub _fErrors: bool,
            pub _rowsOrder: __il::Gc<crate::System::Collections::Hashtable>,
            pub _tables: __il::Gc<crate::System::Collections::ArrayList>,
            pub _writeHierarchy: bool,
        }
        methods {
            inst fn CreateTableHierarchy(dt: __il::Gc<crate::System::Data::DataTable>);
            inst fn DoAssignments(tables: __il::Gc<crate::System::Collections::ArrayList>);
            inst fn EmptyData() -> bool;
            inst fn GenerateColumn(row: __il::Gc<crate::System::Data::DataRow>, col: __il::Gc<crate::System::Data::DataColumn>, version: crate::System::Data::DataRowVersion);
            inst fn GenerateRow(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn GenerateTable(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn GenerateTableErrors(table: __il::Gc<crate::System::Data::DataTable>);
            ctor fn New_DataSet0(ds: __il::Gc<crate::System::Data::DataSet>);
            ctor fn New_DataTable__cordl_bool1(dt: __il::Gc<crate::System::Data::DataTable>, writeHierarchy: bool);
            static fn QualifiedName(prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn Save_DataTable1(xmlw: __il::Gc<crate::System::Xml::XmlWriter>, table: __il::Gc<crate::System::Data::DataTable>) = "Save";
            inst fn Save_XmlWriter0(xmlw: __il::Gc<crate::System::Xml::XmlWriter>) = "Save";
            inst fn _ctor_DataSet0(ds: __il::Gc<crate::System::Data::DataSet>) = ".ctor";
            inst fn _ctor_DataTable__cordl_bool1(dt: __il::Gc<crate::System::Data::DataTable>, writeHierarchy: bool) = ".ctor";
        }
    }
}
