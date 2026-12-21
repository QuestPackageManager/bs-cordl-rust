use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Merger")]
cordl_type! {
    #[il2cpp("System.Data", "Merger", feature = "System+Data+Merger")]
    class Merger: __il::Il2CppObject {
        fields {
            pub _dataSet: __il::Gc<crate::System::Data::DataSet>,
            pub _dataTable: __il::Gc<crate::System::Data::DataTable>,
            pub _preserveChanges: bool,
            pub _missingSchemaAction: crate::System::Data::MissingSchemaAction,
            pub _isStandAlonetable: bool,
            pub _IgnoreNSforTableLookup: bool,
        }
        methods {
            inst fn GetSrcKey(src: __il::Gc<crate::System::Data::DataTable>, dst: __il::Gc<crate::System::Data::DataTable>) -> crate::System::Data::DataKey;
            inst fn MergeConstraints_DataSet0(source: __il::Gc<crate::System::Data::DataSet>) = "MergeConstraints";
            inst fn MergeConstraints_DataTable1(table: __il::Gc<crate::System::Data::DataTable>) = "MergeConstraints";
            inst fn MergeDataSet(source: __il::Gc<crate::System::Data::DataSet>);
            inst fn MergeExtendedProperties(src: __il::Gc<crate::System::Data::PropertyCollection>, dst: __il::Gc<crate::System::Data::PropertyCollection>);
            inst fn MergeRelation(relation: __il::Gc<crate::System::Data::DataRelation>);
            inst fn MergeSchema(table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn MergeTableData(src: __il::Gc<crate::System::Data::DataTable>);
            inst fn MergeTable_DataTable0(src: __il::Gc<crate::System::Data::DataTable>) = "MergeTable";
            inst fn MergeTable_DataTable1(src: __il::Gc<crate::System::Data::DataTable>, dst: __il::Gc<crate::System::Data::DataTable>) = "MergeTable";
            ctor fn New_DataSet0(dataSet: __il::Gc<crate::System::Data::DataSet>, preserveChanges: bool, missingSchemaAction: crate::System::Data::MissingSchemaAction);
            ctor fn New_DataTable1(dataTable: __il::Gc<crate::System::Data::DataTable>, preserveChanges: bool, missingSchemaAction: crate::System::Data::MissingSchemaAction);
            inst fn _ctor_DataSet0(dataSet: __il::Gc<crate::System::Data::DataSet>, preserveChanges: bool, missingSchemaAction: crate::System::Data::MissingSchemaAction) = ".ctor";
            inst fn _ctor_DataTable1(dataTable: __il::Gc<crate::System::Data::DataTable>, preserveChanges: bool, missingSchemaAction: crate::System::Data::MissingSchemaAction) = ".ctor";
        }
    }
}
