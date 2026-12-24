use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpPbeEncryptedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpPbeEncryptedData", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpPbeEncryptedData")]
    class PgpPbeEncryptedData: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedData {
        fields {
            pub keyData: __il::Gc<crate::Org::BouncyCastle::Bcpg::SymmetricKeyEncSessionPacket>,
        }
        methods {
            inst fn CreateStreamCipher(keyAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>;
            inst fn DoGetDataStream(rawPassPhrase: __il::Gc<__il::Il2CppArray<u8>>, clearPassPhrase: bool) -> __il::Gc<crate::System::IO::Stream>;
            inst fn GetDataStream(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::System::IO::Stream>;
            inst fn GetDataStreamRaw(rawPassPhrase: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::IO::Stream>;
            inst fn GetDataStreamUtf8(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::System::IO::Stream>;
            virtual(4) fn GetInputStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New(keyData: __il::Gc<crate::Org::BouncyCastle::Bcpg::SymmetricKeyEncSessionPacket>, encData: __il::Gc<crate::Org::BouncyCastle::Bcpg::InputStreamPacket>);
            inst fn _ctor(keyData: __il::Gc<crate::Org::BouncyCastle::Bcpg::SymmetricKeyEncSessionPacket>, encData: __il::Gc<crate::Org::BouncyCastle::Bcpg::InputStreamPacket>) = ".ctor";
        }
    }
}
