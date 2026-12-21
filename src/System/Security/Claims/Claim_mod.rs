use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Claims+Claim")]
cordl_type! {
    #[il2cpp("System.Security.Claims", "Claim", feature = "System+Security+Claims+Claim")]
    class Claim: __il::Il2CppObject {
        fields {
            pub m_issuer: __il::Gc<__il::Il2CppString>,
            pub m_originalIssuer: __il::Gc<__il::Il2CppString>,
            pub m_type: __il::Gc<__il::Il2CppString>,
            pub m_value: __il::Gc<__il::Il2CppString>,
            pub m_valueType: __il::Gc<__il::Il2CppString>,
            pub m_userSerializationData: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_properties: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub m_propertyLock: __il::Gc<__il::Il2CppObject>,
            pub m_subject: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>,
        }
        methods {
            virtual(4) fn Clone(identity: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>) -> __il::Gc<crate::System::Security::Claims::Claim>;
            ctor fn New_Claim_ClaimsIdentity2(other: __il::Gc<crate::System::Security::Claims::Claim>, subject: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>);
            ctor fn New_Il2CppString_Il2CppString_Il2CppString_Il2CppString_Il2CppString_ClaimsIdentity0(_cordl_type: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, valueType: __il::Gc<__il::Il2CppString>, issuer: __il::Gc<__il::Il2CppString>, originalIssuer: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>);
            ctor fn New_Il2CppString_Il2CppString_Il2CppString_Il2CppString_Il2CppString_ClaimsIdentity_Il2CppString_Il2CppString1(_cordl_type: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, valueType: __il::Gc<__il::Il2CppString>, issuer: __il::Gc<__il::Il2CppString>, originalIssuer: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>, propertyKey: __il::Gc<__il::Il2CppString>, propertyValue: __il::Gc<__il::Il2CppString>);
            inst fn OnDeserializedMethod(context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Claim_ClaimsIdentity2(other: __il::Gc<crate::System::Security::Claims::Claim>, subject: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_Il2CppString_Il2CppString_ClaimsIdentity0(_cordl_type: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, valueType: __il::Gc<__il::Il2CppString>, issuer: __il::Gc<__il::Il2CppString>, originalIssuer: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_Il2CppString_Il2CppString_ClaimsIdentity_Il2CppString_Il2CppString1(_cordl_type: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, valueType: __il::Gc<__il::Il2CppString>, issuer: __il::Gc<__il::Il2CppString>, originalIssuer: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>, propertyKey: __il::Gc<__il::Il2CppString>, propertyValue: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Properties() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn get_Subject() -> __il::Gc<crate::System::Security::Claims::ClaimsIdentity>;
            inst fn get_Type() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Subject(value: __il::Gc<crate::System::Security::Claims::ClaimsIdentity>);
        }
    }
}
