use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Constraint")]
cordl_type! {
    #[il2cpp("System.Data", "Constraint", feature = "System+Data+Constraint")]
    class Constraint: __il::Il2CppObject, contract = Constraint_Methods {
        fields {
            pub _schemaName: __il::Gc<__il::Il2CppString>,
            pub _inCollection: bool,
            pub _dataSet: __il::Gc<crate::System::Data::DataSet>,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _extendedProperties: __il::Gc<crate::System::Data::PropertyCollection>,
        }
        methods {
            abstract(14) fn CanBeRemovedFromCollection(constraint: __il::Gc<crate::System::Data::ConstraintCollection>, fThrowException: bool) -> bool;
            abstract(10) fn CanEnableConstraint() -> bool;
            abstract(13) fn CheckCanAddToCollection(constraint: __il::Gc<crate::System::Data::ConstraintCollection>);
            inst fn CheckConstraint_0() = "CheckConstraint";
            abstract(15) fn CheckConstraint_DataRow_DataRowAction1(row: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction) = "CheckConstraint";
            abstract(16) fn CheckState();
            inst fn CheckStateForProperty();
            abstract(11) fn Clone_DataSet0(destination: __il::Gc<crate::System::Data::DataSet>) -> __il::Gc<crate::System::Data::Constraint> = "Clone";
            abstract(12) fn Clone__cordl_bool1(destination: __il::Gc<crate::System::Data::DataSet>, ignoreNSforTableLookup: bool) -> __il::Gc<crate::System::Data::Constraint> = "Clone";
            abstract(9) fn ContainsColumn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            abstract(18) fn IsConstraintViolated() -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ConstraintName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ExtendedProperties() -> __il::Gc<crate::System::Data::PropertyCollection>;
            virtual(6) fn get_InCollection() -> bool;
            inst fn get_SchemaName() -> __il::Gc<__il::Il2CppString>;
            abstract(8) fn get_Table() -> __il::Gc<crate::System::Data::DataTable>;
            virtual(17) fn get__DataSet() -> __il::Gc<crate::System::Data::DataSet>;
            virtual(5) fn set_ConstraintName(value: __il::Gc<__il::Il2CppString>);
            virtual(7) fn set_InCollection(value: bool);
            inst fn set_SchemaName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
