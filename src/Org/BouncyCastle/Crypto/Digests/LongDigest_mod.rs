use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+LongDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "LongDigest", feature = "Org+BouncyCastle+Crypto+Digests+LongDigest")]
    class LongDigest: __il::Il2CppObject, contract = LongDigest_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub MyByteLength: i32,
            pub xBuf: __il::Gc<__il::Il2CppArray<u8>>,
            pub xBufOff: i32,
            pub byteCount1: i64,
            pub byteCount2: i64,
            pub H1: u64,
            pub H2: u64,
            pub H3: u64,
            pub H4: u64,
            pub H5: u64,
            pub H6: u64,
            pub H7: u64,
            pub H8: u64,
            pub W: __il::Gc<__il::Il2CppArray<u64>>,
            pub wOff: i32,
        }
        methods {
            inst fn AdjustByteCounts();
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            static fn Ch(x: u64, y: u64, z: u64) -> u64;
            abstract(17) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::LongDigest>);
            abstract(16) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn Finish();
            inst fn GetByteLength() -> i32;
            abstract(15) fn GetDigestSize() -> i32;
            static fn Maj(x: u64, y: u64, z: u64) -> u64;
            ctor fn New_0();
            ctor fn New_LongDigest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::LongDigest>);
            inst fn ProcessBlock();
            inst fn ProcessLength(lowW: i64, hiW: i64);
            inst fn ProcessWord(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            virtual(13) fn Reset_0() = "Reset";
            abstract(18) fn Reset_IMemoable1(t: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            static fn Sigma0(x: u64) -> u64;
            static fn Sigma1(x: u64) -> u64;
            static fn Sum0(x: u64) -> u64;
            static fn Sum1(x: u64) -> u64;
            inst fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_LongDigest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::LongDigest>) = ".ctor";
            abstract(14) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
