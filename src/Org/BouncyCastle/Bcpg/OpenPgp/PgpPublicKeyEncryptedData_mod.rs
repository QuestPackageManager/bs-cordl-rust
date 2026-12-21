use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpPublicKeyEncryptedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpPublicKeyEncryptedData", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpPublicKeyEncryptedData")]
    class PgpPublicKeyEncryptedData: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedData {
        fields {
            pub keyData: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyEncSessionPacket>,
        }
        methods {
            inst fn ConfirmCheckSum(sessionInfo: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn GetDataStream(privKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>) -> __il::Gc<crate::System::IO::Stream>;
            static fn GetKeyCipher(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>;
            inst fn GetSymmetricAlgorithm(privKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>) -> crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag;
            ctor fn New(keyData: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyEncSessionPacket>, encData: __il::Gc<crate::Org::BouncyCastle::Bcpg::InputStreamPacket>);
            static fn ProcessEncodedMpi(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>, _cordl_size: i32, mpiEnc: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn RecoverSessionData(privKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(keyData: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyEncSessionPacket>, encData: __il::Gc<crate::Org::BouncyCastle::Bcpg::InputStreamPacket>) = ".ctor";
            inst fn get_KeyId() -> i64;
        }
    }
}
