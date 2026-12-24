use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+IPKMacPrimitivesProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "IPKMacPrimitivesProvider", feature = "Org+BouncyCastle+Crmf+IPKMacPrimitivesProvider")]
    interface IPKMacPrimitivesProvider, contract = IPKMacPrimitivesProvider_Methods {
        methods {
            virtual(0) fn CreateDigest(digestAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            virtual(1) fn CreateMac(macAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>;
        }
    }
}
