use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ExpressionNode")]
cordl_type! {
    #[il2cpp("System.Data", "ExpressionNode", feature = "System+Data+ExpressionNode")]
    class ExpressionNode: __il::Il2CppObject, contract = ExpressionNode_Methods {
        fields {
            pub _table: __il::Gc<crate::System::Data::DataTable>,
        }
        methods {
            abstract(5) fn Bind(table: __il::Gc<crate::System::Data::DataTable>, list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>);
            inst fn BindTable(table: __il::Gc<crate::System::Data::DataTable>);
            virtual(14) fn DependsOn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            abstract(6) fn Eval_0() -> __il::Gc<__il::Il2CppObject> = "Eval";
            abstract(7) fn Eval_DataRow_DataRowVersion1(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "Eval";
            abstract(8) fn Eval_Il2CppArray2(recordNos: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "Eval";
            abstract(11) fn HasLocalAggregate() -> bool;
            abstract(12) fn HasRemoteAggregate() -> bool;
            abstract(9) fn IsConstant() -> bool;
            static fn IsFloat(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            static fn IsFloatSql(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            static fn IsInteger(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            static fn IsIntegerSql(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            static fn IsNumeric(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            static fn IsNumericSql(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            static fn IsSigned(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            static fn IsSignedSql(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            abstract(10) fn IsTableConstant() -> bool;
            static fn IsUnsigned(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            static fn IsUnsignedSql(_cordl_type: crate::System::Data::Common::StorageType) -> bool;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>);
            abstract(13) fn Optimize() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
            inst fn get_FormatProvider() -> __il::Gc<crate::System::IFormatProvider>;
            virtual(4) fn get_IsSqlColumn() -> bool;
            inst fn get_table() -> __il::Gc<crate::System::Data::DataTable>;
        }
    }
}
