use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+ECDHPublicBcpgKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "ECDHPublicBcpgKey", feature = "Org+BouncyCastle+Bcpg+ECDHPublicBcpgKey")]
    class ECDHPublicBcpgKey: crate::Org::BouncyCastle::Bcpg::ECPublicBcpgKey {
        fields {
            pub reserved: u8,
            pub hashFunctionId: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag,
            pub symAlgorithmId: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag,
        }
        methods {
            virtual(5) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_DerObjectIdentifier_ECPoint_HashAlgorithmTag_SymmetricKeyAlgorithmTag1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, symmetricKeyAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag);
            inst fn VerifyHashAlgorithm();
            inst fn VerifySymmetricKeyAlgorithm();
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_ECPoint_HashAlgorithmTag_SymmetricKeyAlgorithmTag1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, symmetricKeyAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag) = ".ctor";
            virtual(10) fn get_HashAlgorithm() -> crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag;
            virtual(9) fn get_Reserved() -> u8;
            virtual(11) fn get_SymmetricKeyAlgorithm() -> crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag;
        }
    }
}
