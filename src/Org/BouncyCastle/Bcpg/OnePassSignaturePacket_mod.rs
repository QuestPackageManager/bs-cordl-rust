use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OnePassSignaturePacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "OnePassSignaturePacket", feature = "Org+BouncyCastle+Bcpg+OnePassSignaturePacket")]
    class OnePassSignaturePacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub version: i32,
            pub sigType: i32,
            pub hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag,
            pub keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag,
            pub keyId: i64,
            pub nested: i32,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_i32_HashAlgorithmTag_PublicKeyAlgorithmTag_i64__cordl_bool1(sigType: i32, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, keyId: i64, isNested: bool);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_i32_HashAlgorithmTag_PublicKeyAlgorithmTag_i64__cordl_bool1(sigType: i32, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, keyId: i64, isNested: bool) = ".ctor";
            inst fn get_HashAlgorithm() -> crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag;
            inst fn get_KeyAlgorithm() -> crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag;
            inst fn get_KeyId() -> i64;
            inst fn get_SignatureType() -> i32;
        }
    }
}
