use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+DefaultDigestAlgorithmIdentifierFinder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "DefaultDigestAlgorithmIdentifierFinder", feature = "Org+BouncyCastle+Cms+DefaultDigestAlgorithmIdentifierFinder")]
    class DefaultDigestAlgorithmIdentifierFinder: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn find_AlgorithmIdentifier0(sigAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier> = "find";
            inst fn find_Il2CppString1(digAlgName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier> = "find";
        }
    }
}
