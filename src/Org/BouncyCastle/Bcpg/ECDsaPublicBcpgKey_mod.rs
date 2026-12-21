use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+ECDsaPublicBcpgKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "ECDsaPublicBcpgKey", feature = "Org+BouncyCastle+Bcpg+ECDsaPublicBcpgKey")]
    class ECDsaPublicBcpgKey: crate::Org::BouncyCastle::Bcpg::ECPublicBcpgKey {
        methods {
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_DerObjectIdentifier_BigInteger2(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encodedPoint: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_DerObjectIdentifier_ECPoint1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_BigInteger2(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encodedPoint: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_ECPoint1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) = ".ctor";
        }
    }
}
