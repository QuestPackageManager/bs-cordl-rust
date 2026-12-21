use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+OpenPgpCfbBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "OpenPgpCfbBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+OpenPgpCfbBlockCipher")]
    class OpenPgpCfbBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub IV: __il::Gc<__il::Il2CppArray<u8>>,
            pub FR: __il::Gc<__il::Il2CppArray<u8>>,
            pub FRE: __il::Gc<__il::Il2CppArray<u8>>,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub blockSize: i32,
            pub count: i32,
            pub forEncryption: bool,
        }
        methods {
            inst fn DecryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn EncryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn EncryptByte(data: u8, blockOff: i32) -> u8;
            inst fn GetBlockSize() -> i32;
            inst fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            inst fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn Reset();
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
