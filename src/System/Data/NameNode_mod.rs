use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+NameNode")]
cordl_type! {
    #[il2cpp("System.Data", "NameNode", feature = "System+Data+NameNode")]
    class NameNode: crate::System::Data::ExpressionNode {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _found: bool,
            pub _column: __il::Gc<crate::System::Data::DataColumn>,
        }
        methods {
            virtual(5) fn Bind(table: __il::Gc<crate::System::Data::DataTable>, list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>);
            virtual(14) fn DependsOn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            virtual(6) fn Eval_0() -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(7) fn Eval_DataRow_DataRowVersion1(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(8) fn Eval_Il2CppArray2(records: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(11) fn HasLocalAggregate() -> bool;
            virtual(12) fn HasRemoteAggregate() -> bool;
            virtual(9) fn IsConstant() -> bool;
            virtual(10) fn IsTableConstant() -> bool;
            ctor fn New_Il2CppArray_i32_i32_0(table: __il::Gc<crate::System::Data::DataTable>, text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, pos: i32);
            ctor fn New_Il2CppString1(table: __il::Gc<crate::System::Data::DataTable>, name: __il::Gc<__il::Il2CppString>);
            virtual(13) fn Optimize() -> __il::Gc<crate::System::Data::ExpressionNode>;
            static fn ParseName(text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, pos: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppArray_i32_i32_0(table: __il::Gc<crate::System::Data::DataTable>, text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, pos: i32) = ".ctor";
            inst fn _ctor_Il2CppString1(table: __il::Gc<crate::System::Data::DataTable>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(4) fn get_IsSqlColumn() -> bool;
        }
    }
}
