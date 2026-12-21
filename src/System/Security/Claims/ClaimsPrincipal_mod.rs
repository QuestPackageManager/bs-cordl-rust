use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Claims+ClaimsPrincipal")]
cordl_type! {
    #[il2cpp("System.Security.Claims", "ClaimsPrincipal", feature = "System+Security+Claims+ClaimsPrincipal")]
    class ClaimsPrincipal: __il::Il2CppObject {
        implements {
            crate::System::Security::Principal::IPrincipal,
        }
        fields {
            pub m_version: __il::Gc<__il::Il2CppString>,
            pub m_serializedClaimsIdentities: __il::Gc<__il::Il2CppString>,
            pub m_identities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Security::Claims::ClaimsIdentity>>>,
        }
        methods {
            inst fn Deserialize(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn DeserializeIdentities(identities: __il::Gc<__il::Il2CppString>);
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnDeserializedMethod(context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnSerializingMethod(context: crate::System::Runtime::Serialization::StreamingContext);
            static fn SelectPrimaryIdentity(identities: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::ClaimsIdentity>>>) -> __il::Gc<crate::System::Security::Claims::ClaimsIdentity>;
            inst fn SerializeIdentities() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            static fn get_ClaimsPrincipalSelector() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Security::Claims::ClaimsPrincipal>>>;
        }
    }
}
