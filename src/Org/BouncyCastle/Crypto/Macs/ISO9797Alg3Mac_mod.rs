use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+ISO9797Alg3Mac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "ISO9797Alg3Mac", feature = "Org+BouncyCastle+Crypto+Macs+ISO9797Alg3Mac")]
    class ISO9797Alg3Mac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub mac: __il::Gc<__il::Il2CppArray<u8>>,
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub bufOff: i32,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub padding: __il::Gc<crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding>,
            pub macSize: i32,
            pub lastKey2: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
            pub lastKey3: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetMacSize() -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_IBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            ctor fn New_IBlockCipherPadding1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, padding: __il::Gc<crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding>);
            ctor fn New_i32_2(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, macSizeInBits: i32);
            ctor fn New_i32_IBlockCipherPadding3(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, macSizeInBits: i32, padding: __il::Gc<crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding>);
            inst fn Reset();
            inst fn Update(input: u8);
            inst fn _ctor_IBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            inst fn _ctor_IBlockCipherPadding1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, padding: __il::Gc<crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding>) = ".ctor";
            inst fn _ctor_i32_2(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, macSizeInBits: i32) = ".ctor";
            inst fn _ctor_i32_IBlockCipherPadding3(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, macSizeInBits: i32, padding: __il::Gc<crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding>) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
