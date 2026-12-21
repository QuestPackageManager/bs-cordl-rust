use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+MacCFBBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "MacCFBBlockCipher", feature = "Org+BouncyCastle+Crypto+Macs+MacCFBBlockCipher")]
    class MacCFBBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub IV: __il::Gc<__il::Il2CppArray<u8>>,
            pub cfbV: __il::Gc<__il::Il2CppArray<u8>>,
            pub cfbOutV: __il::Gc<__il::Il2CppArray<u8>>,
            pub blockSize: i32,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
        }
        methods {
            inst fn GetBlockSize() -> i32;
            inst fn GetMacBlock(mac: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, bitBlockSize: i32);
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn Reset();
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, bitBlockSize: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
