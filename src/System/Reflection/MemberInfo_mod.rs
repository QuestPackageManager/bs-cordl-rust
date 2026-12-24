use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MemberInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "MemberInfo", feature = "System+Reflection+MemberInfo")]
    class MemberInfo: __il::Il2CppObject, contract = MemberInfo_Methods {
        implements {
            crate::System::Reflection::ICustomAttributeProvider,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            abstract(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            abstract(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(2) fn GetHashCode() -> i32;
            abstract(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            abstract(7) fn get_MemberType() -> crate::System::Reflection::MemberTypes;
            virtual(15) fn get_MetadataToken() -> i32;
            virtual(11) fn get_Module() -> __il::Gc<crate::System::Reflection::Module>;
            abstract(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            abstract(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
            static fn op_Equality(left: __il::Gc<crate::System::Reflection::MemberInfo>, right: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::Reflection::MemberInfo>, right: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
        }
    }
}
