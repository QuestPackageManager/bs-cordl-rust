use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+UniqueConstraint")]
cordl_type! {
    #[il2cpp("System.Data", "UniqueConstraint", feature = "System+Data+UniqueConstraint")]
    class UniqueConstraint: crate::System::Data::Constraint {
        fields {
            pub _key: crate::System::Data::DataKey,
            pub _constraintIndex: __il::Gc<crate::System::Data::Index>,
            pub _bPrimaryKey: bool,
            pub _constraintName: __il::Gc<__il::Il2CppString>,
            pub _columnNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(14) fn CanBeRemovedFromCollection(constraints: __il::Gc<crate::System::Data::ConstraintCollection>, fThrowException: bool) -> bool;
            virtual(10) fn CanEnableConstraint() -> bool;
            virtual(13) fn CheckCanAddToCollection(constraints: __il::Gc<crate::System::Data::ConstraintCollection>);
            virtual(15) fn CheckConstraint(row: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction);
            virtual(16) fn CheckState();
            virtual(11) fn Clone_DataSet0(destination: __il::Gc<crate::System::Data::DataSet>) -> __il::Gc<crate::System::Data::Constraint> = "Clone";
            virtual(12) fn Clone_DataSet__cordl_bool1(destination: __il::Gc<crate::System::Data::DataSet>, ignorNSforTableLookup: bool) -> __il::Gc<crate::System::Data::Constraint> = "Clone";
            inst fn Clone_DataTable2(table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::Data::UniqueConstraint> = "Clone";
            inst fn ConstraintIndexClear();
            inst fn ConstraintIndexInitialize();
            virtual(9) fn ContainsColumn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            inst fn Create(constraintName: __il::Gc<__il::Il2CppString>, columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>);
            virtual(0) fn Equals(key2: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(18) fn IsConstraintViolated() -> bool;
            ctor fn New_DataColumn0(column: __il::Gc<crate::System::Data::DataColumn>);
            ctor fn New_Il2CppArray2(columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>);
            ctor fn New_Il2CppString_Il2CppArray1(name: __il::Gc<__il::Il2CppString>, columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>);
            ctor fn New_Il2CppString_Il2CppArray__cordl_bool3(name: __il::Gc<__il::Il2CppString>, columnNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, isPrimaryKey: bool);
            ctor fn New_Il2CppString_Il2CppArray__cordl_bool4(name: __il::Gc<__il::Il2CppString>, columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, isPrimaryKey: bool);
            inst fn NonVirtualCheckState();
            inst fn _ctor_DataColumn0(column: __il::Gc<crate::System::Data::DataColumn>) = ".ctor";
            inst fn _ctor_Il2CppArray2(columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray1(name: __il::Gc<__il::Il2CppString>, columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray__cordl_bool3(name: __il::Gc<__il::Il2CppString>, columnNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, isPrimaryKey: bool) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray__cordl_bool4(name: __il::Gc<__il::Il2CppString>, columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, isPrimaryKey: bool) = ".ctor";
            inst fn get_ColumnNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(19) fn get_Columns() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn get_ColumnsReference() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn get_ConstraintIndex() -> __il::Gc<crate::System::Data::Index>;
            inst fn get_IsPrimaryKey() -> bool;
            inst fn get_Key() -> crate::System::Data::DataKey;
            virtual(8) fn get_Table() -> __il::Gc<crate::System::Data::DataTable>;
            virtual(7) fn set_InCollection(value: bool);
        }
    }
}
