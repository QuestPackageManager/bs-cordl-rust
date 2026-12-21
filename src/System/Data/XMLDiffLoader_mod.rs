use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XMLDiffLoader")]
cordl_type! {
    #[il2cpp("System.Data", "XMLDiffLoader", feature = "System+Data+XMLDiffLoader")]
    class XMLDiffLoader: __il::Il2CppObject {
        fields {
            pub _tables: __il::Gc<crate::System::Collections::ArrayList>,
            pub _dataSet: __il::Gc<crate::System::Data::DataSet>,
            pub _dataTable: __il::Gc<crate::System::Data::DataTable>,
        }
        methods {
            inst fn CreateTablesHierarchy(dt: __il::Gc<crate::System::Data::DataTable>);
            inst fn GetTable(tableName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn LoadDiffGram_DataSet0(ds: __il::Gc<crate::System::Data::DataSet>, dataTextReader: __il::Gc<crate::System::Xml::XmlReader>) = "LoadDiffGram";
            inst fn LoadDiffGram_DataTable1(dt: __il::Gc<crate::System::Data::DataTable>, dataTextReader: __il::Gc<crate::System::Xml::XmlReader>) = "LoadDiffGram";
            ctor fn New();
            inst fn ProcessDiffs_ArrayList1(tableList: __il::Gc<crate::System::Collections::ArrayList>, ssync: __il::Gc<crate::System::Xml::XmlReader>) = "ProcessDiffs";
            inst fn ProcessDiffs_DataSet0(ds: __il::Gc<crate::System::Data::DataSet>, ssync: __il::Gc<crate::System::Xml::XmlReader>) = "ProcessDiffs";
            inst fn ProcessErrors_ArrayList1(dt: __il::Gc<crate::System::Collections::ArrayList>, ssync: __il::Gc<crate::System::Xml::XmlReader>) = "ProcessErrors";
            inst fn ProcessErrors_DataSet0(ds: __il::Gc<crate::System::Data::DataSet>, ssync: __il::Gc<crate::System::Xml::XmlReader>) = "ProcessErrors";
            inst fn ReadOldRowData(ds: __il::Gc<crate::System::Data::DataSet>, table: __il::ByRefMut<__il::Gc<crate::System::Data::DataTable>>, pos: __il::ByRefMut<i32>, row: __il::Gc<crate::System::Xml::XmlReader>) -> i32;
            inst fn SkipWhitespaces(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn _ctor() = ".ctor";
        }
    }
}
