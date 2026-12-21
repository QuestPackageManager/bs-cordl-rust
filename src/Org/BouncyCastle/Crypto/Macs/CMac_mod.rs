use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+CMac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "CMac", feature = "Org+BouncyCastle+Crypto+Macs+CMac")]
    class CMac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub ZEROES: __il::Gc<__il::Il2CppArray<u8>>,
            pub mac: __il::Gc<__il::Il2CppArray<u8>>,
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub bufOff: i32,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub macSize: i32,
            pub L: __il::Gc<__il::Il2CppArray<u8>>,
            pub Lu: __il::Gc<__il::Il2CppArray<u8>>,
            pub Lu2: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            CONSTANT_128: u8 = 135u8;
            CONSTANT_64: u8 = 27u8;
        }
        methods {
            inst fn BlockUpdate(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn DoFinal(outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            static fn DoubleLu(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetMacSize() -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_IBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            ctor fn New_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, macSizeInBits: i32);
            inst fn Reset();
            static fn ShiftLeft(block: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            inst fn Update(input: u8);
            inst fn _ctor_IBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            inst fn _ctor_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, macSizeInBits: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
