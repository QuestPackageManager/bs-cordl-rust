use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ParentForeignKeyConstraintEnumerator")]
cordl_type! {
    #[il2cpp("System.Data", "ParentForeignKeyConstraintEnumerator", feature = "System+Data+ParentForeignKeyConstraintEnumerator")]
    class ParentForeignKeyConstraintEnumerator: crate::System::Data::ForeignKeyConstraintEnumerator {
        fields {
            pub _table: __il::Gc<crate::System::Data::DataTable>,
        }
        methods {
            virtual(4) fn IsValidCandidate(constraint: __il::Gc<crate::System::Data::Constraint>) -> bool;
            ctor fn New(dataSet: __il::Gc<crate::System::Data::DataSet>, inTable: __il::Gc<crate::System::Data::DataTable>);
            inst fn _ctor(dataSet: __il::Gc<crate::System::Data::DataSet>, inTable: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
        }
    }
}
