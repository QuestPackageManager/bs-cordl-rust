use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+TigerDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "TigerDigest", feature = "Org+BouncyCastle+Crypto+Digests+TigerDigest")]
    class TigerDigest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub a: i64,
            pub b: i64,
            pub c: i64,
            pub byteCount: i64,
            pub Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub bOff: i32,
            pub x: __il::Gc<__il::Il2CppArray<i64>>,
            pub xOff: i32,
        }
        consts {
            DigestLength: i32 = 24i32;
            MyByteLength: i32 = 64i32;
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            inst fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn Finish();
            inst fn GetByteLength() -> i32;
            inst fn GetDigestSize() -> i32;
            inst fn KeySchedule();
            ctor fn New_0();
            ctor fn New_TigerDigest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::TigerDigest>);
            inst fn ProcessBlock();
            inst fn ProcessLength(bitLength: i64);
            inst fn ProcessWord(b: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            inst fn Reset_0() = "Reset";
            inst fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn RoundABC(x: i64, mul: i64);
            inst fn RoundBCA(x: i64, mul: i64);
            inst fn RoundCAB(x: i64, mul: i64);
            inst fn UnpackWord(r: i64, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_TigerDigest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::TigerDigest>) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
