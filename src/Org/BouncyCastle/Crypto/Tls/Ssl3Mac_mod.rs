use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+Ssl3Mac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "Ssl3Mac", feature = "Org+BouncyCastle+Crypto+Tls+Ssl3Mac")]
    class Ssl3Mac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub padLength: i32,
            pub secret: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            IPAD_BYTE: u8 = 54u8;
            OPAD_BYTE: u8 = 92u8;
        }
        methods {
            virtual(15) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(16) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            static fn GenPad(b: u8, count: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(13) fn GetMacSize() -> i32;
            virtual(12) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            virtual(17) fn Reset();
            virtual(14) fn Update(input: u8);
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
