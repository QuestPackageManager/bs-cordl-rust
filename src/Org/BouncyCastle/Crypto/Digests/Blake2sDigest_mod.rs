use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Blake2sDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Blake2sDigest", feature = "Org+BouncyCastle+Crypto+Digests+Blake2sDigest")]
    class Blake2sDigest: __il::Il2CppObject {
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
            pub internalState: __il::Gc<__il::Il2CppArray<u32>>,
            pub chainValue: __il::Gc<__il::Il2CppArray<u32>>,
            pub t0: u32,
            pub t1: u32,
            pub f0: u32,
        }
        consts {
            BLOCK_LENGTH_BYTES: i32 = 64i32;
            ROUNDS: i32 = 10i32;
        }
        methods {
            virtual(12) fn BlockUpdate(message: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32);
            virtual(18) fn ClearKey();
            virtual(19) fn ClearSalt();
            inst fn Compress(message: __il::Gc<__il::Il2CppArray<u8>>, messagePos: i32);
            virtual(13) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOffset: i32) -> i32;
            inst fn G(m1: u32, m2: u32, posA: i32, posB: i32, posC: i32, posD: i32);
            virtual(17) fn GetByteLength() -> i32;
            virtual(16) fn GetDigestSize() -> i32;
            inst fn Init();
            inst fn InitializeInternalState();
            ctor fn New_0();
            ctor fn New_Blake2sDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Blake2sDigest>);
            ctor fn New_Il2CppArray3(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_Il2CppArray_Il2CppArray4(key: __il::Gc<__il::Il2CppArray<u8>>, digestBytes: i32, salt: __il::Gc<__il::Il2CppArray<u8>>, personalization: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_2(digestBits: i32);
            virtual(14) fn Reset();
            virtual(11) fn Update(b: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Blake2sDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Blake2sDigest>) = ".ctor";
            inst fn _ctor_Il2CppArray3(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_Il2CppArray_Il2CppArray4(key: __il::Gc<__il::Il2CppArray<u8>>, digestBytes: i32, salt: __il::Gc<__il::Il2CppArray<u8>>, personalization: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_2(digestBits: i32) = ".ctor";
            virtual(15) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn rotr32(x: u32, rot: i32) -> u32;
        }
    }
}
