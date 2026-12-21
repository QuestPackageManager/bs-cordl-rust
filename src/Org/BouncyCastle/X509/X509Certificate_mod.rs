use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509Certificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509Certificate", feature = "Org+BouncyCastle+X509+X509Certificate")]
    class X509Certificate: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        fields {
            pub c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>,
            pub sigAlgName: __il::Gc<__il::Il2CppString>,
            pub sigAlgParams: __il::Gc<__il::Il2CppArray<u8>>,
            pub basicConstraints: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::BasicConstraints>,
            pub keyUsage: __il::Gc<__il::Il2CppArray<bool>>,
            pub cacheLock: __il::Gc<__il::Il2CppObject>,
            pub publicKeyValue: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub hashValueSet: bool,
            pub hashValue: i32,
        }
        methods {
            virtual(41) fn CheckSignature(verifier: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactory>);
            virtual(16) fn CheckValidity_0() = "CheckValidity";
            virtual(17) fn CheckValidity_DateTime1(_cordl_time: crate::System::DateTime) = "CheckValidity";
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(36) fn GetAlternativeNames(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(33) fn GetBasicConstraints() -> i32;
            virtual(38) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(32) fn GetExtendedKeyUsage() -> __il::Gc<crate::System::Collections::IList>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(35) fn GetIssuerAlternativeNames() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(31) fn GetKeyUsage() -> __il::Gc<__il::Il2CppArray<bool>>;
            virtual(37) fn GetPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            virtual(28) fn GetSigAlgParams() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(25) fn GetSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(34) fn GetSubjectAlternativeNames() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(24) fn GetTbsCertificate() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            static fn IsAlgIDEqual(id1: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, id2: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> bool;
            virtual(15) fn IsValid(_cordl_time: crate::System::DateTime) -> bool;
            ctor fn New_0();
            ctor fn New_X509CertificateStructure1(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(39) fn Verify_AsymmetricKeyParameter0(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = "Verify";
            virtual(40) fn Verify_IVerifierFactoryProvider1(verifierProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactoryProvider>) = "Verify";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_X509CertificateStructure1(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>) = ".ctor";
            virtual(13) fn get_CertificateStructure() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>;
            virtual(14) fn get_IsValidNow() -> bool;
            virtual(20) fn get_IssuerDN() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            virtual(29) fn get_IssuerUniqueID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            virtual(23) fn get_NotAfter() -> crate::System::DateTime;
            virtual(22) fn get_NotBefore() -> crate::System::DateTime;
            virtual(19) fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(26) fn get_SigAlgName() -> __il::Gc<__il::Il2CppString>;
            virtual(27) fn get_SigAlgOid() -> __il::Gc<__il::Il2CppString>;
            virtual(21) fn get_SubjectDN() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            virtual(30) fn get_SubjectUniqueID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            virtual(18) fn get_Version() -> i32;
        }
    }
}
