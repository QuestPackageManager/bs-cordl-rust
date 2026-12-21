use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLError")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLError", feature = "OculusStudios+GraphQL+Client+GraphQLError")]
    class GraphQLError: __il::Il2CppObject {
        fields {
            pub _Message_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Severity_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Type_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Code_k__BackingField: crate::System::Nullable_1<i32>,
            pub _APIErrorCode_k__BackingField: crate::System::Nullable_1<i32>,
            pub _Summary_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Description_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _DebugInfo_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsSilent_k__BackingField: bool,
            pub _IsTransient_k__BackingField: bool,
            pub _RequiresReauth_k__BackingField: bool,
            pub _AllowUserRetry_k__BackingField: bool,
            pub _QueryPath_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _FBTraceId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Exception_k__BackingField: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLErrorException>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_APIErrorCode() -> crate::System::Nullable_1<i32>;
            inst fn get_AllowUserRetry() -> bool;
            inst fn get_Code() -> crate::System::Nullable_1<i32>;
            inst fn get_DebugInfo() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Exception() -> __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLErrorException>;
            inst fn get_FBTraceId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsSilent() -> bool;
            inst fn get_IsTransient() -> bool;
            inst fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_QueryPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_RequiresReauth() -> bool;
            inst fn get_Severity() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Summary() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Type() -> __il::Gc<__il::Il2CppString>;
            inst fn set_APIErrorCode(value: crate::System::Nullable_1<i32>);
            inst fn set_AllowUserRetry(value: bool);
            inst fn set_Code(value: crate::System::Nullable_1<i32>);
            inst fn set_DebugInfo(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Description(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Exception(value: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLErrorException>);
            inst fn set_FBTraceId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IsSilent(value: bool);
            inst fn set_IsTransient(value: bool);
            inst fn set_Message(value: __il::Gc<__il::Il2CppString>);
            inst fn set_QueryPath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RequiresReauth(value: bool);
            inst fn set_Severity(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Summary(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Type(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
