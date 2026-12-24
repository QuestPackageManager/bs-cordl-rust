use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IGenericNameProvider")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IGenericNameProvider", feature = "System+Runtime+Serialization+IGenericNameProvider")]
    interface IGenericNameProvider, contract = IGenericNameProvider_Methods {
        methods {
            virtual(4) fn GetGenericTypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn GetNamespaces() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn GetNestedParameterCounts() -> __il::Gc<crate::System::Collections::Generic::IList_1<i32>>;
            virtual(0) fn GetParameterCount() -> i32;
            virtual(2) fn GetParameterName(paramIndex: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ParametersFromBuiltInNamespaces() -> bool;
        }
    }
}
