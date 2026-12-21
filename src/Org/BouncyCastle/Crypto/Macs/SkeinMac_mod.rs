use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+SkeinMac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "SkeinMac", feature = "Org+BouncyCastle+Crypto+Macs+SkeinMac")]
    class SkeinMac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine>,
        }
        consts {
            SKEIN_1024: i32 = 1024i32;
            SKEIN_256: i32 = 256i32;
            SKEIN_512: i32 = 512i32;
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetMacSize() -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_SkeinMac1(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::Macs::SkeinMac>);
            ctor fn New_i32_i32_0(stateSizeBits: i32, digestSizeBits: i32);
            inst fn Reset();
            inst fn Update(inByte: u8);
            inst fn _ctor_SkeinMac1(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::Macs::SkeinMac>) = ".ctor";
            inst fn _ctor_i32_i32_0(stateSizeBits: i32, digestSizeBits: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
