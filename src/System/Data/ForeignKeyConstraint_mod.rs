use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ForeignKeyConstraint")]
cordl_type! {
    #[il2cpp("System.Data", "ForeignKeyConstraint", feature = "System+Data+ForeignKeyConstraint")]
    class ForeignKeyConstraint: crate::System::Data::Constraint {
        fields {
            pub _deleteRule: crate::System::Data::Rule,
            pub _updateRule: crate::System::Data::Rule,
            pub _acceptRejectRule: crate::System::Data::AcceptRejectRule,
            pub _childKey: crate::System::Data::DataKey,
            pub _parentKey: crate::System::Data::DataKey,
            pub _constraintName: __il::Gc<__il::Il2CppString>,
            pub _parentColumnNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _childColumnNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _parentTableName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(14) fn CanBeRemovedFromCollection(constraints: __il::Gc<crate::System::Data::ConstraintCollection>, fThrowException: bool) -> bool;
            virtual(10) fn CanEnableConstraint() -> bool;
            inst fn CascadeCommit(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn CascadeDelete(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn CascadeRollback(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn CascadeUpdate(row: __il::Gc<crate::System::Data::DataRow>);
            virtual(13) fn CheckCanAddToCollection(constraints: __il::Gc<crate::System::Data::ConstraintCollection>);
            inst fn CheckCanClearParentTable(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn CheckCanRemoveParentRow(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn CheckCascade(row: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction);
            virtual(15) fn CheckConstraint(childRow: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction);
            virtual(16) fn CheckState();
            virtual(11) fn Clone_DataSet0(destination: __il::Gc<crate::System::Data::DataSet>) -> __il::Gc<crate::System::Data::Constraint> = "Clone";
            virtual(12) fn Clone_DataSet__cordl_bool1(destination: __il::Gc<crate::System::Data::DataSet>, ignorNSforTableLookup: bool) -> __il::Gc<crate::System::Data::Constraint> = "Clone";
            inst fn Clone_DataTable2(destination: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::Data::ForeignKeyConstraint> = "Clone";
            virtual(9) fn ContainsColumn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            inst fn Create(relationName: __il::Gc<__il::Il2CppString>, parentColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, childColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>);
            virtual(0) fn Equals(key: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn FindParentRelation() -> __il::Gc<crate::System::Data::DataRelation>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(18) fn IsConstraintViolated() -> bool;
            inst fn IsKeyNull(values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> bool;
            ctor fn New_Il2CppArray_Il2CppArray0(parentColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, childColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>);
            ctor fn New_Il2CppString_Il2CppArray_Il2CppArray1(constraintName: __il::Gc<__il::Il2CppString>, parentColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, childColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>);
            ctor fn New_Il2CppString_Il2CppString_Il2CppArray_Il2CppArray_AcceptRejectRule_Rule_Rule2(constraintName: __il::Gc<__il::Il2CppString>, parentTableName: __il::Gc<__il::Il2CppString>, parentColumnNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, childColumnNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, acceptRejectRule: crate::System::Data::AcceptRejectRule, deleteRule: crate::System::Data::Rule, updateRule: crate::System::Data::Rule);
            inst fn NonVirtualCheckState();
            inst fn _ctor_Il2CppArray_Il2CppArray0(parentColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, childColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_Il2CppArray1(constraintName: __il::Gc<__il::Il2CppString>, parentColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, childColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppArray_Il2CppArray_AcceptRejectRule_Rule_Rule2(constraintName: __il::Gc<__il::Il2CppString>, parentTableName: __il::Gc<__il::Il2CppString>, parentColumnNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, childColumnNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, acceptRejectRule: crate::System::Data::AcceptRejectRule, deleteRule: crate::System::Data::Rule, updateRule: crate::System::Data::Rule) = ".ctor";
            virtual(20) fn get_AcceptRejectRule() -> crate::System::Data::AcceptRejectRule;
            inst fn get_ChildColumnNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_ChildKey() -> crate::System::Data::DataKey;
            virtual(19) fn get_Columns() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            virtual(22) fn get_DeleteRule() -> crate::System::Data::Rule;
            inst fn get_ParentColumnNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_ParentKey() -> crate::System::Data::DataKey;
            virtual(24) fn get_RelatedColumns() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn get_RelatedColumnsReference() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            virtual(25) fn get_RelatedTable() -> __il::Gc<crate::System::Data::DataTable>;
            virtual(8) fn get_Table() -> __il::Gc<crate::System::Data::DataTable>;
            virtual(26) fn get_UpdateRule() -> crate::System::Data::Rule;
            virtual(21) fn set_AcceptRejectRule(value: crate::System::Data::AcceptRejectRule);
            virtual(23) fn set_DeleteRule(value: crate::System::Data::Rule);
            virtual(27) fn set_UpdateRule(value: crate::System::Data::Rule);
        }
    }
}
