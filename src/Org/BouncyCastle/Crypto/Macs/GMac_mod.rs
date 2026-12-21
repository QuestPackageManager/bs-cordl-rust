use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+GMac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "GMac", feature = "Org+BouncyCastle+Crypto+Macs+GMac")]
    class GMac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::GcmBlockCipher>,
            pub macSizeBits: i32,
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetMacSize() -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_GcmBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::GcmBlockCipher>);
            ctor fn New_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::GcmBlockCipher>, macSizeBits: i32);
            inst fn Reset();
            inst fn Update(input: u8);
            inst fn _ctor_GcmBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::GcmBlockCipher>) = ".ctor";
            inst fn _ctor_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::GcmBlockCipher>, macSizeBits: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
