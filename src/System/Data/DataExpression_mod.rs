use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataExpression")]
cordl_type! {
    #[il2cpp("System.Data", "DataExpression", feature = "System+Data+DataExpression")]
    class DataExpression: __il::Il2CppObject {
        implements {
            crate::System::Data::IFilter,
        }
        fields {
            pub _originalExpression: __il::Gc<__il::Il2CppString>,
            pub _parsed: bool,
            pub _bound: bool,
            pub _expr: __il::Gc<crate::System::Data::ExpressionNode>,
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _storageType: crate::System::Data::Common::StorageType,
            pub _dataType: __il::Gc<crate::System::Type>,
            pub _dependency: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>,
        }
        methods {
            inst fn Bind(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn DependsOn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            inst fn Evaluate_0() -> __il::Gc<__il::Il2CppObject> = "Evaluate";
            inst fn Evaluate_DataRow_DataRowVersion1(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "Evaluate";
            inst fn GetDependency() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn HasLocalAggregate() -> bool;
            inst fn HasRemoteAggregate() -> bool;
            inst fn Invoke(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> bool;
            inst fn IsTableAggregate() -> bool;
            static fn IsUnknown(value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_DataTable_Il2CppString0(table: __il::Gc<crate::System::Data::DataTable>, expression: __il::Gc<__il::Il2CppString>);
            ctor fn New_Type1(table: __il::Gc<crate::System::Data::DataTable>, expression: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            static fn ToBoolean(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor_DataTable_Il2CppString0(table: __il::Gc<crate::System::Data::DataTable>, expression: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Type1(table: __il::Gc<crate::System::Data::DataTable>, expression: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Expression() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HasValue() -> bool;
        }
    }
}
