use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+DefaultSignatureAlgorithmIdentifierFinder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "DefaultSignatureAlgorithmIdentifierFinder", feature = "Org+BouncyCastle+Cms+DefaultSignatureAlgorithmIdentifierFinder")]
    class DefaultSignatureAlgorithmIdentifierFinder: __il::Il2CppObject {
        methods {
            static fn CreatePssParams(hashAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, saltSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsassaPssParameters>;
            inst fn Find(sigAlgName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            static fn Generate(signatureAlgorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
