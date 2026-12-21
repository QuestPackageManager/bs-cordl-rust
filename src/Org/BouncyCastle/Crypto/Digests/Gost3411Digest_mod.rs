use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Gost3411Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Gost3411Digest", feature = "Org+BouncyCastle+Crypto+Digests+Gost3411Digest")]
    class Gost3411Digest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub H: __il::Gc<__il::Il2CppArray<u8>>,
            pub L: __il::Gc<__il::Il2CppArray<u8>>,
            pub M: __il::Gc<__il::Il2CppArray<u8>>,
            pub Sum: __il::Gc<__il::Il2CppArray<u8>>,
            pub C: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>,
            pub xBuf: __il::Gc<__il::Il2CppArray<u8>>,
            pub xBufOff: i32,
            pub byteCount: u64,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub sBox: __il::Gc<__il::Il2CppArray<u8>>,
            pub K: __il::Gc<__il::Il2CppArray<u8>>,
            pub a: __il::Gc<__il::Il2CppArray<u8>>,
            pub wS: __il::Gc<__il::Il2CppArray<i16>>,
            pub w_S: __il::Gc<__il::Il2CppArray<i16>>,
            pub S: __il::Gc<__il::Il2CppArray<u8>>,
            pub U: __il::Gc<__il::Il2CppArray<u8>>,
            pub V: __il::Gc<__il::Il2CppArray<u8>>,
            pub W: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            DIGEST_LENGTH: i32 = 32i32;
        }
        methods {
            inst fn A(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            inst fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn E(key: __il::Gc<__il::Il2CppArray<u8>>, s: __il::Gc<__il::Il2CppArray<u8>>, sOff: i32, input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            inst fn GetByteLength() -> i32;
            inst fn GetDigestSize() -> i32;
            static fn MakeC() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>;
            ctor fn New_0();
            ctor fn New_Gost3411Digest2(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Gost3411Digest>);
            ctor fn New_Il2CppArray1(sBoxParam: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn P(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Reset_0() = "Reset";
            inst fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Gost3411Digest2(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Gost3411Digest>) = ".ctor";
            inst fn _ctor_Il2CppArray1(sBoxParam: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            static fn cpyBytesToShort(S: __il::Gc<__il::Il2CppArray<u8>>, wS: __il::Gc<__il::Il2CppArray<i16>>);
            static fn cpyShortToBytes(wS: __il::Gc<__il::Il2CppArray<i16>>, S: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn finish();
            inst fn fw(input: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn processBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            inst fn sumByteArray(input: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
