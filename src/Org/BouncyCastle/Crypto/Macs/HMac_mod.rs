use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+HMac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "HMac", feature = "Org+BouncyCastle+Crypto+Macs+HMac")]
    class HMac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub digestSize: i32,
            pub blockLength: i32,
            pub ipadState: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>,
            pub opadState: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>,
            pub inputPad: __il::Gc<__il::Il2CppArray<u8>>,
            pub outputBuf: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            IPAD: u8 = 54u8;
            OPAD: u8 = 92u8;
        }
        methods {
            virtual(16) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(17) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(14) fn GetMacSize() -> i32;
            virtual(12) fn GetUnderlyingDigest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            virtual(13) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            virtual(18) fn Reset();
            virtual(15) fn Update(input: u8);
            static fn XorPad(pad: __il::Gc<__il::Il2CppArray<u8>>, len: i32, n: u8);
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
