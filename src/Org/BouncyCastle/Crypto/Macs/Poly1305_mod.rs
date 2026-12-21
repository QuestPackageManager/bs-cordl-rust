use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+Poly1305")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "Poly1305", feature = "Org+BouncyCastle+Crypto+Macs+Poly1305")]
    class Poly1305: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub singleByte: __il::Gc<__il::Il2CppArray<u8>>,
            pub r0: u32,
            pub r1: u32,
            pub r2: u32,
            pub r3: u32,
            pub r4: u32,
            pub s1: u32,
            pub s2: u32,
            pub s3: u32,
            pub s4: u32,
            pub k0: u32,
            pub k1: u32,
            pub k2: u32,
            pub k3: u32,
            pub currentBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub currentBlockOffset: i32,
            pub h0: u32,
            pub h1: u32,
            pub h2: u32,
            pub h3: u32,
            pub h4: u32,
        }
        consts {
            BlockSize: i32 = 16i32;
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetMacSize() -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_0();
            ctor fn New_IBlockCipher1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            inst fn ProcessBlock();
            inst fn Reset();
            inst fn SetKey(key: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IBlockCipher1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            static fn mul32x32_64(i1: u32, i2: u32) -> u64;
        }
    }
}
