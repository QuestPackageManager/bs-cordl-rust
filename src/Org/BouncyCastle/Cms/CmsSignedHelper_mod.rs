use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedHelper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedHelper", feature = "Org+BouncyCastle+Cms+CmsSignedHelper")]
    class CmsSignedHelper: __il::Il2CppObject {
        methods {
            inst fn AddCertsFromSet(certs: __il::Gc<crate::System::Collections::IList>, certSet: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            inst fn AddCrlsFromSet(crls: __il::Gc<crate::System::Collections::IList>, crlSet: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            static fn AddEntries(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digest: __il::Gc<__il::Il2CppString>, encryption: __il::Gc<__il::Il2CppString>);
            inst fn CreateAttributeStore(_cordl_type: __il::Gc<__il::Il2CppString>, certSet: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn CreateCertificateStore(_cordl_type: __il::Gc<__il::Il2CppString>, certSet: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn CreateCrlStore(_cordl_type: __il::Gc<__il::Il2CppString>, crlSet: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn FixAlgID(algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn GetDigestAlgName(digestAlgOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetDigestAliases(algName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GetDigestInstance(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            inst fn GetEncAlgorithmIdentifier(encOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigX509Parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn GetEncOid(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, digestOID: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetEncryptionAlgName(encryptionAlgOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetSignatureInstance(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
