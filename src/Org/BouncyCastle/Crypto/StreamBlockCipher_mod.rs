use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+StreamBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "StreamBlockCipher", feature = "Org+BouncyCastle+Crypto+StreamBlockCipher")]
    class StreamBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IStreamCipher,
        }
        fields {
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub oneByte: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            inst fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn Reset();
            inst fn ReturnByte(input: u8) -> u8;
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
