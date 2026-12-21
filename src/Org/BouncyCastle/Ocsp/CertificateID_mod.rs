use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+CertificateID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "CertificateID", feature = "Org+BouncyCastle+Ocsp+CertificateID")]
    class CertificateID: __il::Il2CppObject {
        fields {
            pub id: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID>,
        }
        consts {
            HashSha1: &'static str = "1.3.14.3.2.26";
        }
        methods {
            static fn CreateCertID(hashAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, issuerCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID>;
            static fn DeriveCertificateID(original: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, newSerialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetIssuerKeyHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetIssuerNameHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn MatchesIssuer(issuerCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> bool;
            ctor fn New_CertID0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID>);
            ctor fn New_Il2CppString_X509Certificate_BigInteger1(hashAlgorithm: __il::Gc<__il::Il2CppString>, issuerCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID>;
            inst fn _ctor_CertID0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID>) = ".ctor";
            inst fn _ctor_Il2CppString_X509Certificate_BigInteger1(hashAlgorithm: __il::Gc<__il::Il2CppString>, issuerCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_HashAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
