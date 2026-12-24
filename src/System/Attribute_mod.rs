use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Attribute")]
cordl_type! {
    #[il2cpp("System", "Attribute", feature = "System+Attribute")]
    class Attribute: __il::Il2CppObject, contract = Attribute_Methods {
        methods {
            static fn AreFieldValuesEqual(thisValue: __il::Gc<__il::Il2CppObject>, thatValue: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetCustomAttribute_Assembly2(element: __il::Gc<crate::System::Reflection::Assembly>, attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Attribute> = "GetCustomAttribute";
            static fn GetCustomAttribute_Assembly__cordl_bool3(element: __il::Gc<crate::System::Reflection::Assembly>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<crate::System::Attribute> = "GetCustomAttribute";
            static fn GetCustomAttribute_MemberInfo0(element: __il::Gc<crate::System::Reflection::MemberInfo>, attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Attribute> = "GetCustomAttribute";
            static fn GetCustomAttribute_MemberInfo__cordl_bool1(element: __il::Gc<crate::System::Reflection::MemberInfo>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<crate::System::Attribute> = "GetCustomAttribute";
            static fn GetCustomAttributes_Assembly10(element: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_Assembly_Type8(element: __il::Gc<crate::System::Reflection::Assembly>, attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_Assembly_Type__cordl_bool9(element: __il::Gc<crate::System::Reflection::Assembly>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_Assembly__cordl_bool11(element: __il::Gc<crate::System::Reflection::Assembly>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo2(element: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo_Type0(element: __il::Gc<crate::System::Reflection::MemberInfo>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo_Type__cordl_bool1(element: __il::Gc<crate::System::Reflection::MemberInfo>, _cordl_type: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo__cordl_bool3(element: __il::Gc<crate::System::Reflection::MemberInfo>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_Module_Type__cordl_bool7(element: __il::Gc<crate::System::Reflection::Module>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_Module__cordl_bool6(element: __il::Gc<crate::System::Reflection::Module>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_ParameterInfo_Type__cordl_bool4(element: __il::Gc<crate::System::Reflection::ParameterInfo>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_ParameterInfo__cordl_bool5(element: __il::Gc<crate::System::Reflection::ParameterInfo>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            virtual(2) fn GetHashCode() -> i32;
            static fn InternalGetCustomAttributes_EventInfo1(element: __il::Gc<crate::System::Reflection::EventInfo>, _cordl_type: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "InternalGetCustomAttributes";
            static fn InternalGetCustomAttributes_PropertyInfo0(element: __il::Gc<crate::System::Reflection::PropertyInfo>, _cordl_type: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "InternalGetCustomAttributes";
            static fn InternalIsDefined_EventInfo1(element: __il::Gc<crate::System::Reflection::EventInfo>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool = "InternalIsDefined";
            static fn InternalIsDefined_PropertyInfo0(element: __il::Gc<crate::System::Reflection::PropertyInfo>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool = "InternalIsDefined";
            static fn InternalParamGetCustomAttributes(parameter: __il::Gc<crate::System::Reflection::ParameterInfo>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>;
            virtual(6) fn IsDefaultAttribute() -> bool;
            static fn IsDefined_MemberInfo_Type0(element: __il::Gc<crate::System::Reflection::MemberInfo>, attributeType: __il::Gc<crate::System::Type>) -> bool = "IsDefined";
            static fn IsDefined__cordl_bool1(element: __il::Gc<crate::System::Reflection::MemberInfo>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool = "IsDefined";
            virtual(5) fn Match(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_TypeId() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
