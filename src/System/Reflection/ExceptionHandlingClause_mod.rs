use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ExceptionHandlingClause")]
cordl_type! {
    #[il2cpp("System.Reflection", "ExceptionHandlingClause", feature = "System+Reflection+ExceptionHandlingClause")]
    class ExceptionHandlingClause: __il::Il2CppObject {
        fields {
            pub catch_type: __il::Gc<crate::System::Type>,
            pub filter_offset: i32,
            pub flags: crate::System::Reflection::ExceptionHandlingClauseOptions,
            pub try_offset: i32,
            pub try_length: i32,
            pub handler_offset: i32,
            pub handler_length: i32,
        }
        methods {
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
