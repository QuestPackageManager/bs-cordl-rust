use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpV3SignatureGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpV3SignatureGenerator", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpV3SignatureGenerator")]
    class PgpV3SignatureGenerator: __il::Il2CppObject {
        fields {
            pub keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag,
            pub hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag,
            pub privKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>,
            pub sig: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
            pub dig: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub signatureType: i32,
            pub lastb: u8,
        }
        methods {
            inst fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>;
            inst fn GenerateOnePassVersion(isNested: bool) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpOnePassSignature>;
            inst fn InitSign_SecureRandom1(sigType: i32, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "InitSign";
            inst fn InitSign_i32_PgpPrivateKey0(sigType: i32, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>) = "InitSign";
            ctor fn New(keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag);
            inst fn Update_Il2CppArray1(b: __il::Gc<__il::Il2CppArray<u8>>) = "Update";
            inst fn Update_Il2CppArray_i32_i32_2(b: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "Update";
            inst fn Update_u8_0(b: u8) = "Update";
            inst fn _ctor(keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag) = ".ctor";
            inst fn doCanonicalUpdateByte(b: u8);
            inst fn doUpdateByte(b: u8);
            inst fn doUpdateCRLF();
        }
    }
}
