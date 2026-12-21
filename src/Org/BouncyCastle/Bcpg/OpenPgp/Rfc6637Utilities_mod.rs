use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+Rfc6637Utilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "Rfc6637Utilities", feature = "Org+BouncyCastle+Bcpg+OpenPgp+Rfc6637Utilities")]
    class Rfc6637Utilities: __il::Il2CppObject {
        methods {
            static fn CreateKey(pubKeyData: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, s: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateUserKeyingMaterial(pubKeyData: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetAgreementAlgorithm(pubKeyData: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>) -> __il::Gc<__il::Il2CppString>;
            static fn GetKeyEncryptionOID(algID: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            static fn GetKeyLength(algID: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag) -> i32;
            static fn Kdf(digestAlg: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, s: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, keyLen: i32, parameters: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
