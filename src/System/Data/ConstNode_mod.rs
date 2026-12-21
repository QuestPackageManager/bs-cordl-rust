use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ConstNode")]
cordl_type! {
    #[il2cpp("System.Data", "ConstNode", feature = "System+Data+ConstNode")]
    class ConstNode: crate::System::Data::ExpressionNode {
        fields {
            pub _val: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(5) fn Bind(table: __il::Gc<crate::System::Data::DataTable>, list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>);
            virtual(6) fn Eval_0() -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(7) fn Eval_DataRow_DataRowVersion1(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(8) fn Eval_Il2CppArray2(recordNos: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(11) fn HasLocalAggregate() -> bool;
            virtual(12) fn HasRemoteAggregate() -> bool;
            virtual(9) fn IsConstant() -> bool;
            virtual(10) fn IsTableConstant() -> bool;
            ctor fn New_DataTable_ValueType_Il2CppObject0(table: __il::Gc<crate::System::Data::DataTable>, _cordl_type: crate::System::Data::ValueType, constant: __il::Gc<__il::Il2CppObject>);
            ctor fn New__cordl_bool1(table: __il::Gc<crate::System::Data::DataTable>, _cordl_type: crate::System::Data::ValueType, constant: __il::Gc<__il::Il2CppObject>, fParseQuotes: bool);
            virtual(13) fn Optimize() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn SmallestDecimal(constant: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn SmallestNumeric(constant: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor_DataTable_ValueType_Il2CppObject0(table: __il::Gc<crate::System::Data::DataTable>, _cordl_type: crate::System::Data::ValueType, constant: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor__cordl_bool1(table: __il::Gc<crate::System::Data::DataTable>, _cordl_type: crate::System::Data::ValueType, constant: __il::Gc<__il::Il2CppObject>, fParseQuotes: bool) = ".ctor";
        }
    }
}
