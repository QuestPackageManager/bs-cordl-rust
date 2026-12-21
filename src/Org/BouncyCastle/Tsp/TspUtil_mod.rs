use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TspUtil")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TspUtil", feature = "Org+BouncyCastle+Tsp+TspUtil")]
    class TspUtil: __il::Il2CppObject {
        methods {
            static fn CreateDigestInstance(digestAlgOID: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            static fn GetCriticalExtensionOids(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            static fn GetDigestAlgName(digestAlgOID: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetDigestLength(digestAlgOID: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetExtensionOids(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::System::Collections::IList>;
            static fn GetNonCriticalExtensionOids(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            static fn GetSignatureTimestamps(signerInfo: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>) -> __il::Gc<crate::System::Collections::ICollection>;
            ctor fn New();
            static fn ValidateCertificate(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn _ctor() = ".ctor";
        }
    }
}
