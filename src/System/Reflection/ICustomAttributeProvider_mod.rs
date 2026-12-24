use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ICustomAttributeProvider")]
cordl_type! {
    #[il2cpp("System.Reflection", "ICustomAttributeProvider", feature = "System+Reflection+ICustomAttributeProvider")]
    interface ICustomAttributeProvider, contract = ICustomAttributeProvider_Methods {
        methods {
            virtual(1) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(0) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(2) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
        }
    }
}
