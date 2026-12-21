use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+UnaryNode")]
cordl_type! {
    #[il2cpp("System.Data", "UnaryNode", feature = "System+Data+UnaryNode")]
    class UnaryNode: crate::System::Data::ExpressionNode {
        fields {
            pub _op: i32,
            pub _right: __il::Gc<crate::System::Data::ExpressionNode>,
        }
        methods {
            virtual(5) fn Bind(table: __il::Gc<crate::System::Data::DataTable>, list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>);
            virtual(14) fn DependsOn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            inst fn EvalUnaryOp(op: i32, vl: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn Eval_0() -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(7) fn Eval_DataRow_DataRowVersion1(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(8) fn Eval_Il2CppArray2(recordNos: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(11) fn HasLocalAggregate() -> bool;
            virtual(12) fn HasRemoteAggregate() -> bool;
            virtual(9) fn IsConstant() -> bool;
            virtual(10) fn IsTableConstant() -> bool;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>, op: i32, right: __il::Gc<crate::System::Data::ExpressionNode>);
            virtual(13) fn Optimize() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>, op: i32, right: __il::Gc<crate::System::Data::ExpressionNode>) = ".ctor";
        }
    }
}
