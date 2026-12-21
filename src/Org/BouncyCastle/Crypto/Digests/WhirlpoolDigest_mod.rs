use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+WhirlpoolDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "WhirlpoolDigest", feature = "Org+BouncyCastle+Crypto+Digests+WhirlpoolDigest")]
    class WhirlpoolDigest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub _rc: __il::Gc<__il::Il2CppArray<i64>>,
            pub _buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _bufferPos: i32,
            pub _bitCount: __il::Gc<__il::Il2CppArray<i16>>,
            pub _hash: __il::Gc<__il::Il2CppArray<i64>>,
            pub _K: __il::Gc<__il::Il2CppArray<i64>>,
            pub _L: __il::Gc<__il::Il2CppArray<i64>>,
            pub _block: __il::Gc<__il::Il2CppArray<i64>>,
            pub _state: __il::Gc<__il::Il2CppArray<i64>>,
        }
        consts {
            BITCOUNT_ARRAY_SIZE: i32 = 32i32;
            BYTE_LENGTH: i32 = 64i32;
            DIGEST_LENGTH_BYTES: i32 = 64i32;
            REDUCTION_POLYNOMIAL: i32 = 285i32;
            ROUNDS: i32 = 10i32;
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            inst fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetByteLength() -> i32;
            inst fn GetDigestSize() -> i32;
            ctor fn New_0();
            ctor fn New_WhirlpoolDigest1(originalDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::WhirlpoolDigest>);
            inst fn Reset_0() = "Reset";
            inst fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_WhirlpoolDigest1(originalDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::WhirlpoolDigest>) = ".ctor";
            static fn bytesToLongFromBuffer(buffer: __il::Gc<__il::Il2CppArray<u8>>, startPos: i32) -> i64;
            static fn convertLongToByteArray(inputLong: i64, outputArray: __il::Gc<__il::Il2CppArray<u8>>, offSet: i32);
            inst fn copyBitLength() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn finish();
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn increment();
            static fn maskWithReductionPolynomial(input: i32) -> i32;
            static fn packIntoLong(b7: i32, b6: i32, b5: i32, b4: i32, b3: i32, b2: i32, b1: i32, b0: i32) -> i64;
            inst fn processBlock();
            inst fn processFilledBuffer();
        }
    }
}
