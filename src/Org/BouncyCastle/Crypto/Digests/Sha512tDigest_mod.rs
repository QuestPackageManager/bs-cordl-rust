use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Sha512tDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Sha512tDigest", feature = "Org+BouncyCastle+Crypto+Digests+Sha512tDigest")]
    class Sha512tDigest: crate::Org::BouncyCastle::Crypto::Digests::LongDigest, fields_at = 0x84 {
        fields {
            pub digestLength: i32,
            pub H1t: u64,
            pub H2t: u64,
            pub H3t: u64,
            pub H4t: u64,
            pub H5t: u64,
            pub H6t: u64,
            pub H7t: u64,
            pub H8t: u64,
        }
        consts {
            A5: u64 = 11936128518282651045u64;
        }
        methods {
            virtual(17) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            virtual(16) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn GetDigestSize() -> i32;
            ctor fn New_Sha512tDigest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha512tDigest>);
            ctor fn New_i32_0(bitLength: i32);
            virtual(13) fn Reset_0() = "Reset";
            virtual(18) fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            static fn UInt32_To_BE(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32, max: i32);
            static fn UInt64_To_BE(n: u64, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32, max: i32);
            inst fn _ctor_Sha512tDigest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Sha512tDigest>) = ".ctor";
            inst fn _ctor_i32_0(bitLength: i32) = ".ctor";
            virtual(14) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn tIvGenerate(bitLength: i32);
        }
    }
}
