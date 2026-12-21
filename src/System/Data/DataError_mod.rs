use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataError")]
cordl_type! {
    #[il2cpp("System.Data", "DataError", feature = "System+Data+DataError")]
    class DataError: __il::Il2CppObject {
        fields {
            pub _rowError: __il::Gc<__il::Il2CppString>,
            pub _count: i32,
            pub _errorList: __il::Gc<__il::Il2CppArray<crate::System::Data::DataError_ColumnError>>,
        }
        types {
            #[cfg(feature = "System+Data+DataError+ColumnError")]
            pub ColumnError = crate::System::Data::DataError_ColumnError;
        }
        methods {
            inst fn Clear_1() = "Clear";
            inst fn Clear_DataColumn0(column: __il::Gc<crate::System::Data::DataColumn>) = "Clear";
            inst fn GetColumnError(column: __il::Gc<crate::System::Data::DataColumn>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetColumnsInError() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn IndexOf(column: __il::Gc<crate::System::Data::DataColumn>) -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppString1(rowError: __il::Gc<__il::Il2CppString>);
            inst fn SetColumnError(column: __il::Gc<crate::System::Data::DataColumn>, error: __il::Gc<__il::Il2CppString>);
            inst fn SetText(errorText: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(rowError: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_HasErrors() -> bool;
            inst fn get_Text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+DataError+ColumnError")]
cordl_type! {
    #[il2cpp("System.Data", "DataError/ColumnError", feature = "System+Data+DataError+ColumnError")]
    struct DataError_ColumnError {
        fields {
            pub _column: __il::Gc<crate::System::Data::DataColumn>,
            pub _error: __il::Gc<__il::Il2CppString>,
        }
    }
}
