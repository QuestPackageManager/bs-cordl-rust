use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+ISignerInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "ISignerInfoGenerator", feature = "Org+BouncyCastle+Cms+ISignerInfoGenerator")]
    interface ISignerInfoGenerator, contract = ISignerInfoGenerator_Methods {
        methods {
            virtual(0) fn Generate(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, calculatedDigest: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerInfo>;
        }
    }
}
