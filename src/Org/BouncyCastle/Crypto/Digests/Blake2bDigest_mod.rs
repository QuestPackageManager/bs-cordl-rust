use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Blake2bDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Blake2bDigest", feature = "Org+BouncyCastle+Crypto+Digests+Blake2bDigest")]
    class Blake2bDigest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
        }
        fields {
            pub digestLength: i32,
            pub keyLength: i32,
            pub salt: __il::Gc<__il::Il2CppArray<u8>>,
            pub personalization: __il::Gc<__il::Il2CppArray<u8>>,
            pub key: __il::Gc<__il::Il2CppArray<u8>>,
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub bufferPos: i32,
            pub internalState: __il::Gc<__il::Il2CppArray<u64>>,
            pub chainValue: __il::Gc<__il::Il2CppArray<u64>>,
            pub t0: u64,
            pub t1: u64,
            pub f0: u64,
        }
        consts {
            BLOCK_LENGTH_BYTES: i32 = 128i32;
            ROUNDS: i32 = 12i32;
        }
        methods {
            virtual(12) fn BlockUpdate(message: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32);
            virtual(18) fn ClearKey();
            virtual(19) fn ClearSalt();
            inst fn Compress(message: __il::Gc<__il::Il2CppArray<u8>>, messagePos: i32);
            virtual(13) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOffset: i32) -> i32;
            inst fn G(m1: u64, m2: u64, posA: i32, posB: i32, posC: i32, posD: i32);
            virtual(17) fn GetByteLength() -> i32;
            virtual(16) fn GetDigestSize() -> i32;
            inst fn Init();
            inst fn InitializeInternalState();
            ctor fn New_0();
            ctor fn New_Blake2bDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Blake2bDigest>);
            ctor fn New_Il2CppArray3(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_Il2CppArray_Il2CppArray4(key: __il::Gc<__il::Il2CppArray<u8>>, digestLength: i32, salt: __il::Gc<__il::Il2CppArray<u8>>, personalization: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_2(digestSize: i32);
            virtual(14) fn Reset();
            static fn Rotr64(x: u64, rot: i32) -> u64;
            virtual(11) fn Update(b: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Blake2bDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Blake2bDigest>) = ".ctor";
            inst fn _ctor_Il2CppArray3(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_Il2CppArray_Il2CppArray4(key: __il::Gc<__il::Il2CppArray<u8>>, digestLength: i32, salt: __il::Gc<__il::Il2CppArray<u8>>, personalization: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_2(digestSize: i32) = ".ctor";
            virtual(15) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
