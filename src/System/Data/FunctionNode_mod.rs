use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+FunctionNode")]
cordl_type! {
    #[il2cpp("System.Data", "FunctionNode", feature = "System+Data+FunctionNode")]
    class FunctionNode: crate::System::Data::ExpressionNode {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _info: i32,
            pub _argumentCount: i32,
            pub _arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::ExpressionNode>>>,
            pub _capturedLimiter: __il::Gc<crate::System::Data::TypeLimiter>,
        }
        methods {
            inst fn AddArgument(argument: __il::Gc<crate::System::Data::ExpressionNode>);
            virtual(5) fn Bind(table: __il::Gc<crate::System::Data::DataTable>, list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>);
            inst fn Check();
            virtual(14) fn DependsOn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            inst fn EvalFunction(id: crate::System::Data::FunctionId, argumentValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn Eval_0() -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(7) fn Eval_DataRow_DataRowVersion1(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(8) fn Eval_Il2CppArray2(recordNos: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "Eval";
            inst fn GetDataType(node: __il::Gc<crate::System::Data::ExpressionNode>) -> __il::Gc<crate::System::Type>;
            virtual(11) fn HasLocalAggregate() -> bool;
            virtual(12) fn HasRemoteAggregate() -> bool;
            virtual(9) fn IsConstant() -> bool;
            virtual(10) fn IsTableConstant() -> bool;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>, name: __il::Gc<__il::Il2CppString>);
            virtual(13) fn Optimize() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Aggregate() -> crate::System::Data::FunctionId;
            inst fn get_IsAggregate() -> bool;
        }
    }
}
