use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ParameterInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "ParameterInfo", feature = "System+Reflection+ParameterInfo")]
    class ParameterInfo: __il::Il2CppObject {
        implements {
            crate::System::Reflection::ICustomAttributeProvider,
            crate::System::Runtime::InteropServices::_ParameterInfo,
            crate::System::Runtime::Serialization::IObjectReference,
        }
        fields {
            pub AttrsImpl: crate::System::Reflection::ParameterAttributes,
            pub ClassImpl: __il::Gc<crate::System::Type>,
            pub DefaultValueImpl: __il::Gc<__il::Il2CppObject>,
            pub MemberImpl: __il::Gc<crate::System::Reflection::MemberInfo>,
            pub NameImpl: __il::Gc<__il::Il2CppString>,
            pub PositionImpl: i32,
        }
        consts {
            MetadataToken_ParamDef: i32 = 134217728i32;
        }
        methods {
            virtual(16) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(15) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            inst fn GetRealObject(context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
            virtual(14) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_Attributes() -> crate::System::Reflection::ParameterAttributes;
            virtual(13) fn get_DefaultValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_IsIn() -> bool;
            inst fn get_IsOptional() -> bool;
            inst fn get_IsOut() -> bool;
            virtual(9) fn get_Member() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            virtual(10) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_ParameterType() -> __il::Gc<crate::System::Type>;
            virtual(12) fn get_Position() -> i32;
        }
    }
}
