use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+LookupNode")]
cordl_type! {
    #[il2cpp("System.Data", "LookupNode", feature = "System+Data+LookupNode")]
    class LookupNode: crate::System::Data::ExpressionNode {
        fields {
            pub _relationName: __il::Gc<__il::Il2CppString>,
            pub _columnName: __il::Gc<__il::Il2CppString>,
            pub _column: __il::Gc<crate::System::Data::DataColumn>,
            pub _relation: __il::Gc<crate::System::Data::DataRelation>,
        }
        methods {
            virtual(5) fn Bind(table: __il::Gc<crate::System::Data::DataTable>, list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>);
            virtual(14) fn DependsOn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            virtual(6) fn Eval_0() -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(7) fn Eval_DataRow_DataRowVersion1(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(8) fn Eval_Il2CppArray2(recordNos: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(11) fn HasLocalAggregate() -> bool;
            virtual(12) fn HasRemoteAggregate() -> bool;
            virtual(9) fn IsConstant() -> bool;
            virtual(10) fn IsTableConstant() -> bool;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>, columnName: __il::Gc<__il::Il2CppString>, relationName: __il::Gc<__il::Il2CppString>);
            virtual(13) fn Optimize() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>, columnName: __il::Gc<__il::Il2CppString>, relationName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
