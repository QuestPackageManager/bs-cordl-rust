use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509V2AttributeCertificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509V2AttributeCertificate", feature = "Org+BouncyCastle+X509+X509V2AttributeCertificate")]
    class X509V2AttributeCertificate: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        implements {
            crate::Org::BouncyCastle::X509::IX509AttributeCertificate,
            crate::Org::BouncyCastle::X509::IX509Extension,
        }
        fields {
            pub cert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>,
            pub notBefore: crate::System::DateTime,
            pub notAfter: crate::System::DateTime,
        }
        methods {
            virtual(44) fn CheckSignature(verifier: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactory>);
            virtual(38) fn CheckValidity_0() = "CheckValidity";
            virtual(39) fn CheckValidity_DateTime1(date: crate::System::DateTime) = "CheckValidity";
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(46) fn GetAttributes_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Attribute>>> = "GetAttributes";
            virtual(47) fn GetAttributes_Il2CppString1(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Attribute>>> = "GetAttributes";
            virtual(45) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(35) fn GetIssuerUniqueID() -> __il::Gc<__il::Il2CppArray<bool>>;
            static fn GetObject(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>;
            virtual(41) fn GetSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            virtual(37) fn IsValid(date: crate::System::DateTime) -> bool;
            ctor fn New_AttributeCertificate2(cert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>);
            ctor fn New_Il2CppArray1(encoded: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream0(encIn: __il::Gc<crate::System::IO::Stream>);
            virtual(42) fn Verify_AsymmetricKeyParameter0(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = "Verify";
            virtual(43) fn Verify_IVerifierFactoryProvider1(verifierProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactoryProvider>) = "Verify";
            inst fn _ctor_AttributeCertificate2(cert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>) = ".ctor";
            inst fn _ctor_Il2CppArray1(encoded: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream0(encIn: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            virtual(31) fn get_Holder() -> __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateHolder>;
            virtual(36) fn get_IsValidNow() -> bool;
            virtual(32) fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateIssuer>;
            virtual(34) fn get_NotAfter() -> crate::System::DateTime;
            virtual(33) fn get_NotBefore() -> crate::System::DateTime;
            virtual(30) fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(40) fn get_SignatureAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(29) fn get_Version() -> i32;
        }
    }
}
