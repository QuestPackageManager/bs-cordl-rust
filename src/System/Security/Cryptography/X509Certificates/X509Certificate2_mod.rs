use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Certificate2")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Certificate2", feature = "System+Security+Cryptography+X509Certificates+X509Certificate2")]
    class X509Certificate2: crate::System::Security::Cryptography::X509Certificates::X509Certificate {
        fields {
            pub lazyRawData: __il::Gc<__il::Il2CppArray<u8>>,
            pub lazySignatureAlgorithm: __il::Gc<crate::System::Security::Cryptography::Oid>,
            pub lazyVersion: i32,
            pub lazySubjectName: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>,
            pub lazyIssuerName: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>,
            pub lazyPublicKey: __il::Gc<crate::System::Security::Cryptography::X509Certificates::PublicKey>,
            pub lazyPrivateKey: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>,
            pub lazyExtensions: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ExtensionCollection>,
        }
        methods {
            static fn CreateCustomExtensionIfAny(oid: __il::Gc<crate::System::Security::Cryptography::Oid>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Extension>;
            static fn GetCertContentType(rawData: __il::Gc<__il::Il2CppArray<u8>>) -> crate::System::Security::Cryptography::X509Certificates::X509ContentType;
            inst fn GetNameInfo(nameType: crate::System::Security::Cryptography::X509Certificates::X509NameType, forIssuer: bool) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_Il2CppArray1(rawData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString3(fileName: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_X509Certificate2Impl2(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl>);
            ctor fn New_X509Certificate4(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>);
            virtual(7) fn Reset();
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(18) fn ToString__cordl_bool1(verbose: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn Verify() -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(rawData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString3(fileName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_X509Certificate2Impl2(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl>) = ".ctor";
            inst fn _ctor_X509Certificate4(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>) = ".ctor";
            inst fn get_Extensions() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ExtensionCollection>;
            inst fn get_HasPrivateKey() -> bool;
            inst fn get_Impl() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl>;
            inst fn get_IssuerName() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>;
            inst fn get_NotAfter() -> crate::System::DateTime;
            inst fn get_NotBefore() -> crate::System::DateTime;
            inst fn get_PrivateKey() -> __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>;
            inst fn get_PublicKey() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::PublicKey>;
            inst fn get_RawData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_SerialNumber() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SignatureAlgorithm() -> __il::Gc<crate::System::Security::Cryptography::Oid>;
            inst fn get_SubjectName() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>;
            inst fn get_Thumbprint() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> i32;
        }
    }
}
