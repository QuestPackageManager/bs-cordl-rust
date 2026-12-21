use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509Certificate")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509Certificate", feature = "Mono+Security+X509+X509Certificate")]
    class X509Certificate: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub decoder: __il::Gc<crate::Mono::Security::ASN1>,
            pub m_encodedcert: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_from: crate::System::DateTime,
            pub m_until: crate::System::DateTime,
            pub issuer: __il::Gc<crate::Mono::Security::ASN1>,
            pub m_issuername: __il::Gc<__il::Il2CppString>,
            pub m_keyalgo: __il::Gc<__il::Il2CppString>,
            pub m_keyalgoparams: __il::Gc<__il::Il2CppArray<u8>>,
            pub subject: __il::Gc<crate::Mono::Security::ASN1>,
            pub m_subject: __il::Gc<__il::Il2CppString>,
            pub m_publickey: __il::Gc<__il::Il2CppArray<u8>>,
            pub signature: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_signaturealgo: __il::Gc<__il::Il2CppString>,
            pub m_signaturealgoparams: __il::Gc<__il::Il2CppArray<u8>>,
            pub certhash: __il::Gc<__il::Il2CppArray<u8>>,
            pub _rsa: __il::Gc<crate::System::Security::Cryptography::RSA>,
            pub _dsa: __il::Gc<crate::System::Security::Cryptography::DSA>,
            pub version: i32,
            pub serialnumber: __il::Gc<__il::Il2CppArray<u8>>,
            pub issuerUniqueID: __il::Gc<__il::Il2CppArray<u8>>,
            pub subjectUniqueID: __il::Gc<__il::Il2CppArray<u8>>,
            pub extensions: __il::Gc<crate::Mono::Security::X509::X509ExtensionCollection>,
        }
        methods {
            virtual(18) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetUnsignedBigInteger(integer: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(data: __il::Gc<__il::Il2CppArray<u8>>);
            static fn PEM(_cordl_type: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Parse(data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn VerifySignature_AsymmetricAlgorithm2(aa: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>) -> bool = "VerifySignature";
            inst fn VerifySignature_DSA0(dsa: __il::Gc<crate::System::Security::Cryptography::DSA>) -> bool = "VerifySignature";
            inst fn VerifySignature_RSA1(rsa: __il::Gc<crate::System::Security::Cryptography::RSA>) -> bool = "VerifySignature";
            inst fn WasCurrent(instant: crate::System::DateTime) -> bool;
            inst fn _ctor(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_DSA() -> __il::Gc<crate::System::Security::Cryptography::DSA>;
            inst fn get_Extensions() -> __il::Gc<crate::Mono::Security::X509::X509ExtensionCollection>;
            inst fn get_Hash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_IsCurrent() -> bool;
            inst fn get_IsSelfSigned() -> bool;
            virtual(5) fn get_IssuerName() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_KeyAlgorithm() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_KeyAlgorithmParameters() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(9) fn get_PublicKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn get_RSA() -> __il::Gc<crate::System::Security::Cryptography::RSA>;
            virtual(12) fn get_RawData() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(13) fn get_SerialNumber() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(14) fn get_Signature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(15) fn get_SubjectName() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_ValidFrom() -> crate::System::DateTime;
            virtual(17) fn get_ValidUntil() -> crate::System::DateTime;
            inst fn get_Version() -> i32;
            inst fn set_DSA(value: __il::Gc<crate::System::Security::Cryptography::DSA>);
            virtual(8) fn set_KeyAlgorithmParameters(value: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(11) fn set_RSA(value: __il::Gc<crate::System::Security::Cryptography::RSA>);
        }
    }
}
