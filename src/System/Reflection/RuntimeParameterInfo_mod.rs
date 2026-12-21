use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+RuntimeParameterInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimeParameterInfo", feature = "System+Reflection+RuntimeParameterInfo")]
    class RuntimeParameterInfo: crate::System::Reflection::ParameterInfo {
        fields {
            pub marshalAs: __il::Gc<crate::System::Runtime::InteropServices::MarshalAsAttribute>,
        }
        methods {
            static fn FormatParameters(sb: __il::Gc<crate::System::Text::StringBuilder>, p: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, callingConvention: crate::System::Reflection::CallingConventions, serialization: bool);
            virtual(16) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(15) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            inst fn GetDefaultValueImpl(pinfo: __il::Gc<crate::System::Reflection::ParameterInfo>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetPseudoCustomAttributes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetPseudoCustomAttributesData() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::CustomAttributeData>>>;
            virtual(14) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            ctor fn New_Il2CppString_Type_i32_i32_Il2CppObject_MemberInfo_MarshalAsAttribute0(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, position: i32, attrs: i32, defaultValue: __il::Gc<__il::Il2CppObject>, member: __il::Gc<crate::System::Reflection::MemberInfo>, marshalAs: __il::Gc<crate::System::Runtime::InteropServices::MarshalAsAttribute>);
            ctor fn New_ParameterInfo_MemberInfo1(pinfo: __il::Gc<crate::System::Reflection::ParameterInfo>, member: __il::Gc<crate::System::Reflection::MemberInfo>);
            ctor fn New_Type_MemberInfo_MarshalAsAttribute2(_cordl_type: __il::Gc<crate::System::Type>, member: __il::Gc<crate::System::Reflection::MemberInfo>, marshalAs: __il::Gc<crate::System::Runtime::InteropServices::MarshalAsAttribute>);
            static fn _New_ParameterInfo0(pinfo: __il::Gc<crate::System::Reflection::ParameterInfo>, member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Reflection::ParameterInfo> = "New";
            static fn _New_Type_MarshalAsAttribute1(_cordl_type: __il::Gc<crate::System::Type>, member: __il::Gc<crate::System::Reflection::MemberInfo>, marshalAs: __il::Gc<crate::System::Runtime::InteropServices::MarshalAsAttribute>) -> __il::Gc<crate::System::Reflection::ParameterInfo> = "New";
            inst fn _ctor_Il2CppString_Type_i32_i32_Il2CppObject_MemberInfo_MarshalAsAttribute0(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, position: i32, attrs: i32, defaultValue: __il::Gc<__il::Il2CppObject>, member: __il::Gc<crate::System::Reflection::MemberInfo>, marshalAs: __il::Gc<crate::System::Runtime::InteropServices::MarshalAsAttribute>) = ".ctor";
            inst fn _ctor_ParameterInfo_MemberInfo1(pinfo: __il::Gc<crate::System::Reflection::ParameterInfo>, member: __il::Gc<crate::System::Reflection::MemberInfo>) = ".ctor";
            inst fn _ctor_Type_MemberInfo_MarshalAsAttribute2(_cordl_type: __il::Gc<crate::System::Type>, member: __il::Gc<crate::System::Reflection::MemberInfo>, marshalAs: __il::Gc<crate::System::Runtime::InteropServices::MarshalAsAttribute>) = ".ctor";
            virtual(13) fn get_DefaultValue() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
