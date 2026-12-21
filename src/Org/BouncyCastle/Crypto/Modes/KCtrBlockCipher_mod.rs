use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+KCtrBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "KCtrBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+KCtrBlockCipher")]
    class KCtrBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
            crate::Org::BouncyCastle::Crypto::IStreamCipher,
        }
        fields {
            pub IV: __il::Gc<__il::Il2CppArray<u8>>,
            pub ofbV: __il::Gc<__il::Il2CppArray<u8>>,
            pub ofbOutV: __il::Gc<__il::Il2CppArray<u8>>,
            pub initialised: bool,
            pub byteCount: i32,
            pub blockSize: i32,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
        }
        methods {
            inst fn CalculateByte(b: u8) -> u8;
            inst fn GetBlockSize() -> i32;
            inst fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            inst fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn Reset();
            inst fn ReturnByte(input: u8) -> u8;
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            inst fn checkCounter();
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsPartialBlockOkay() -> bool;
            inst fn incrementCounterAt(pos: i32);
        }
    }
}
