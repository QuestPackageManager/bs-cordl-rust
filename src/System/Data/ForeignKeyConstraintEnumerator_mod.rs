use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ForeignKeyConstraintEnumerator")]
cordl_type! {
    #[il2cpp("System.Data", "ForeignKeyConstraintEnumerator", feature = "System+Data+ForeignKeyConstraintEnumerator")]
    class ForeignKeyConstraintEnumerator: crate::System::Data::ConstraintEnumerator {
        methods {
            inst fn GetForeignKeyConstraint() -> __il::Gc<crate::System::Data::ForeignKeyConstraint>;
            virtual(4) fn IsValidCandidate(constraint: __il::Gc<crate::System::Data::Constraint>) -> bool;
            ctor fn New(dataSet: __il::Gc<crate::System::Data::DataSet>);
            inst fn _ctor(dataSet: __il::Gc<crate::System::Data::DataSet>) = ".ctor";
        }
    }
}
