use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+AggregateNode")]
cordl_type! {
    #[il2cpp("System.Data", "AggregateNode", feature = "System+Data+AggregateNode")]
    class AggregateNode: crate::System::Data::ExpressionNode {
        fields {
            pub _type: crate::System::Data::AggregateType,
            pub _aggregate: crate::System::Data::Aggregate,
            pub _local: bool,
            pub _relationName: __il::Gc<__il::Il2CppString>,
            pub _columnName: __il::Gc<__il::Il2CppString>,
            pub _childTable: __il::Gc<crate::System::Data::DataTable>,
            pub _column: __il::Gc<crate::System::Data::DataColumn>,
            pub _relation: __il::Gc<crate::System::Data::DataRelation>,
        }
        methods {
            static fn Bind_DataRelation1(relation: __il::Gc<crate::System::Data::DataRelation>, list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>) = "Bind";
            virtual(5) fn Bind_DataTable0(table: __il::Gc<crate::System::Data::DataTable>, list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>) = "Bind";
            virtual(14) fn DependsOn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            virtual(6) fn Eval_0() -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(7) fn Eval_DataRow_DataRowVersion1(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(8) fn Eval_Il2CppArray2(records: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(11) fn HasLocalAggregate() -> bool;
            virtual(12) fn HasRemoteAggregate() -> bool;
            virtual(9) fn IsConstant() -> bool;
            virtual(10) fn IsTableConstant() -> bool;
            ctor fn New_DataTable_FunctionId_Il2CppString0(table: __il::Gc<crate::System::Data::DataTable>, aggregateType: crate::System::Data::FunctionId, columnName: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool_Il2CppString1(table: __il::Gc<crate::System::Data::DataTable>, aggregateType: crate::System::Data::FunctionId, columnName: __il::Gc<__il::Il2CppString>, local: bool, relationName: __il::Gc<__il::Il2CppString>);
            virtual(13) fn Optimize() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn _ctor_DataTable_FunctionId_Il2CppString0(table: __il::Gc<crate::System::Data::DataTable>, aggregateType: crate::System::Data::FunctionId, columnName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppString1(table: __il::Gc<crate::System::Data::DataTable>, aggregateType: crate::System::Data::FunctionId, columnName: __il::Gc<__il::Il2CppString>, local: bool, relationName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
