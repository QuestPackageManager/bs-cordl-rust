use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+KeyDerivationFunc")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "KeyDerivationFunc", feature = "Org+BouncyCastle+Asn1+Pkcs+KeyDerivationFunc")]
    class KeyDerivationFunc: crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier {
        methods {
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
        }
    }
}
