use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509Crl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509Crl", feature = "Org+BouncyCastle+X509+X509Crl")]
    class X509Crl: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        fields {
            pub c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>,
            pub sigAlgName: __il::Gc<__il::Il2CppString>,
            pub sigAlgParams: __il::Gc<__il::Il2CppArray<u8>>,
            pub isIndirect: bool,
            pub hashValueSet: bool,
            pub hashValue: i32,
        }
        methods {
            virtual(16) fn CheckSignature(verifier: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactory>);
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(13) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(21) fn GetRevokedCertificate(serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509CrlEntry>;
            virtual(22) fn GetRevokedCertificates() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(27) fn GetSigAlgParams() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(24) fn GetSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(23) fn GetTbsCertList() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            virtual(28) fn IsRevoked(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> bool;
            inst fn LoadCrlEntries() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            ctor fn New(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn Verify_AsymmetricKeyParameter0(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = "Verify";
            virtual(15) fn Verify_IVerifierFactoryProvider1(verifierProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactoryProvider>) = "Verify";
            inst fn _ctor(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>) = ".ctor";
            virtual(29) fn get_IsIndirectCrl() -> bool;
            virtual(18) fn get_IssuerDN() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            virtual(20) fn get_NextUpdate() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>;
            virtual(25) fn get_SigAlgName() -> __il::Gc<__il::Il2CppString>;
            virtual(26) fn get_SigAlgOid() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_ThisUpdate() -> crate::System::DateTime;
            virtual(17) fn get_Version() -> i32;
        }
    }
}
