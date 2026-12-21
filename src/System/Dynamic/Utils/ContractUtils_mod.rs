use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+Utils+ContractUtils")]
cordl_type! {
    #[il2cpp("System.Dynamic.Utils", "ContractUtils", feature = "System+Dynamic+Utils+ContractUtils")]
    class ContractUtils: __il::Il2CppObject {
        methods {
            static fn GetParamName(paramName: __il::Gc<__il::Il2CppString>, index: i32) -> __il::Gc<__il::Il2CppString>;
            static fn Requires(precondition: bool, paramName: __il::Gc<__il::Il2CppString>);
            static fn RequiresArrayRange<T>(array: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, offset: i32, count: i32, offsetName: __il::Gc<__il::Il2CppString>, countName: __il::Gc<__il::Il2CppString>);
            static fn RequiresNotNullItems<T>(array: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, arrayName: __il::Gc<__il::Il2CppString>);
            static fn RequiresNotNull_Il2CppObject_Il2CppString0(value: __il::Gc<__il::Il2CppObject>, paramName: __il::Gc<__il::Il2CppString>) = "RequiresNotNull";
            static fn RequiresNotNull_i32_1(value: __il::Gc<__il::Il2CppObject>, paramName: __il::Gc<__il::Il2CppString>, index: i32) = "RequiresNotNull";
            static fn get_Unreachable() -> __il::Gc<crate::System::Exception>;
        }
    }
}
