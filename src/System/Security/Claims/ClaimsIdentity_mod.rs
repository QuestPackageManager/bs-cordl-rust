use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Claims+ClaimsIdentity")]
cordl_type! {
    #[il2cpp("System.Security.Claims", "ClaimsIdentity", feature = "System+Security+Claims+ClaimsIdentity")]
    class ClaimsIdentity: __il::Il2CppObject {
        implements {
            crate::System::Security::Principal::IIdentity,
        }
        fields {
            pub m_userSerializationData: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_instanceClaims: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Security::Claims::Claim>>>,
            pub m_externalClaims: __il::Gc<crate::System::Collections::ObjectModel::Collection_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>>>,
            pub m_nameType: __il::Gc<__il::Il2CppString>,
            pub m_roleType: __il::Gc<__il::Il2CppString>,
            pub m_version: __il::Gc<__il::Il2CppString>,
            pub m_actor: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>,
            pub m_authenticationType: __il::Gc<__il::Il2CppString>,
            pub m_bootstrapContext: __il::Gc<__il::Il2CppObject>,
            pub m_label: __il::Gc<__il::Il2CppString>,
            pub m_serializedNameType: __il::Gc<__il::Il2CppString>,
            pub m_serializedRoleType: __il::Gc<__il::Il2CppString>,
            pub m_serializedClaims: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn AddClaim(claim: __il::Gc<crate::System::Security::Claims::Claim>);
            virtual(9) fn Clone() -> __il::Gc<crate::System::Security::Claims::ClaimsIdentity>;
            inst fn Deserialize(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, useContext: bool);
            inst fn DeserializeClaims(serializedClaims: __il::Gc<__il::Il2CppString>);
            virtual(11) fn FindFirst(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::Claims::Claim>;
            virtual(12) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn IsCircular(subject: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>) -> bool;
            ctor fn New_0();
            ctor fn New_ClaimsIdentity4(other: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>);
            ctor fn New_IEnumerable_1_1(claims: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>);
            ctor fn New_IIdentity_IEnumerable_1_Il2CppString_Il2CppString_Il2CppString2(identity: __il::Gc<crate::System::Security::Principal::IIdentity>, claims: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>, authenticationType: __il::Gc<__il::Il2CppString>, nameType: __il::Gc<__il::Il2CppString>, roleType: __il::Gc<__il::Il2CppString>);
            ctor fn New_IIdentity_IEnumerable_1_Il2CppString_Il2CppString_Il2CppString__cordl_bool3(identity: __il::Gc<crate::System::Security::Principal::IIdentity>, claims: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>, authenticationType: __il::Gc<__il::Il2CppString>, nameType: __il::Gc<__il::Il2CppString>, roleType: __il::Gc<__il::Il2CppString>, checkAuthType: bool);
            ctor fn New_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnDeserializedMethod(context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnDeserializingMethod(context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnSerializingMethod(context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SafeAddClaim(claim: __il::Gc<crate::System::Security::Claims::Claim>);
            inst fn SafeAddClaims(claims: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>);
            inst fn SerializeClaims() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ClaimsIdentity4(other: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>) = ".ctor";
            inst fn _ctor_IEnumerable_1_1(claims: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>) = ".ctor";
            inst fn _ctor_IIdentity_IEnumerable_1_Il2CppString_Il2CppString_Il2CppString2(identity: __il::Gc<crate::System::Security::Principal::IIdentity>, claims: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>, authenticationType: __il::Gc<__il::Il2CppString>, nameType: __il::Gc<__il::Il2CppString>, roleType: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_IIdentity_IEnumerable_1_Il2CppString_Il2CppString_Il2CppString__cordl_bool3(identity: __il::Gc<crate::System::Security::Principal::IIdentity>, claims: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>, authenticationType: __il::Gc<__il::Il2CppString>, nameType: __il::Gc<__il::Il2CppString>, roleType: __il::Gc<__il::Il2CppString>, checkAuthType: bool) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Actor() -> __il::Gc<crate::System::Security::Claims::ClaimsIdentity>;
            virtual(6) fn get_AuthenticationType() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Claims() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Claims::Claim>>>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NameClaimType() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Actor(value: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>);
        }
    }
}
