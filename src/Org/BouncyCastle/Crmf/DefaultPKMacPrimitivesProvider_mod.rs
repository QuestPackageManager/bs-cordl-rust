use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+DefaultPKMacPrimitivesProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "DefaultPKMacPrimitivesProvider", feature = "Org+BouncyCastle+Crmf+DefaultPKMacPrimitivesProvider")]
    class DefaultPKMacPrimitivesProvider: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider,
        }
        methods {
            inst fn CreateDigest(digestAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            inst fn CreateMac(macAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
