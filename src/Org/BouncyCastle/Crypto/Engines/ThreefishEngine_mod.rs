use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+ThreefishEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "ThreefishEngine", feature = "Org+BouncyCastle+Crypto+Engines+ThreefishEngine")]
    class ThreefishEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub blocksizeBytes: i32,
            pub blocksizeWords: i32,
            pub currentBlock: __il::Gc<__il::Il2CppArray<u64>>,
            pub t: __il::Gc<__il::Il2CppArray<u64>>,
            pub kw: __il::Gc<__il::Il2CppArray<u64>>,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::ThreefishEngine_ThreefishCipher>,
            pub forEncryption: bool,
        }
        consts {
            BLOCKSIZE_1024: i32 = 1024i32;
            BLOCKSIZE_256: i32 = 256i32;
            BLOCKSIZE_512: i32 = 512i32;
            C_240: u64 = 2004413935125273122u64;
            MAX_ROUNDS: i32 = 80i32;
            ROUNDS_1024: i32 = 80i32;
            ROUNDS_256: i32 = 72i32;
            ROUNDS_512: i32 = 72i32;
            TWEAK_SIZE_BYTES: i32 = 16i32;
            TWEAK_SIZE_WORDS: i32 = 2i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Engines+ThreefishEngine+Threefish1024Cipher")]
            pub Threefish1024Cipher = crate::Org::BouncyCastle::Crypto::Engines::ThreefishEngine_Threefish1024Cipher;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Engines+ThreefishEngine+Threefish256Cipher")]
            pub Threefish256Cipher = crate::Org::BouncyCastle::Crypto::Engines::ThreefishEngine_Threefish256Cipher;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Engines+ThreefishEngine+Threefish512Cipher")]
            pub Threefish512Cipher = crate::Org::BouncyCastle::Crypto::Engines::ThreefishEngine_Threefish512Cipher;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Engines+ThreefishEngine+ThreefishCipher")]
            pub ThreefishCipher = crate::Org::BouncyCastle::Crypto::Engines::ThreefishEngine_ThreefishCipher;
        }
        methods {
            static fn BytesToWord(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u64;
            virtual(13) fn GetBlockSize() -> i32;
            virtual(10) fn Init_ICipherParameters0(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) = "Init";
            inst fn Init_Il2CppArray_Il2CppArray1(forEncryption: bool, key: __il::Gc<__il::Il2CppArray<u64>>, tweak: __il::Gc<__il::Il2CppArray<u64>>) = "Init";
            ctor fn New(blocksizeBits: i32);
            inst fn ProcessBlock_Il2CppArray1(inWords: __il::Gc<__il::Il2CppArray<u64>>, outWords: __il::Gc<__il::Il2CppArray<u64>>) -> i32 = "ProcessBlock";
            virtual(15) fn ProcessBlock_i32_Il2CppArray_i32_0(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessBlock";
            virtual(14) fn Reset();
            static fn RotlXor(x: u64, n: i32, _cordl_xor: u64) -> u64;
            inst fn SetKey(key: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn SetTweak(tweak: __il::Gc<__il::Il2CppArray<u64>>);
            static fn WordToBytes(word: u64, bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn XorRotr(x: u64, n: i32, _cordl_xor: u64) -> u64;
            inst fn _ctor(blocksizeBits: i32) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+ThreefishEngine+Threefish1024Cipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "ThreefishEngine/Threefish1024Cipher", feature = "Org+BouncyCastle+Crypto+Engines+ThreefishEngine+Threefish1024Cipher")]
    class ThreefishEngine_Threefish1024Cipher: crate::Org::BouncyCastle::Crypto::Engines::ThreefishEngine_ThreefishCipher {
        consts {
            ROTATION_0_0: i32 = 24i32;
            ROTATION_0_1: i32 = 13i32;
            ROTATION_0_2: i32 = 8i32;
            ROTATION_0_3: i32 = 47i32;
            ROTATION_0_4: i32 = 8i32;
            ROTATION_0_5: i32 = 17i32;
            ROTATION_0_6: i32 = 22i32;
            ROTATION_0_7: i32 = 37i32;
            ROTATION_1_0: i32 = 38i32;
            ROTATION_1_1: i32 = 19i32;
            ROTATION_1_2: i32 = 10i32;
            ROTATION_1_3: i32 = 55i32;
            ROTATION_1_4: i32 = 49i32;
            ROTATION_1_5: i32 = 18i32;
            ROTATION_1_6: i32 = 23i32;
            ROTATION_1_7: i32 = 52i32;
            ROTATION_2_0: i32 = 33i32;
            ROTATION_2_1: i32 = 4i32;
            ROTATION_2_2: i32 = 51i32;
            ROTATION_2_3: i32 = 13i32;
            ROTATION_2_4: i32 = 34i32;
            ROTATION_2_5: i32 = 41i32;
            ROTATION_2_6: i32 = 59i32;
            ROTATION_2_7: i32 = 17i32;
            ROTATION_3_0: i32 = 5i32;
            ROTATION_3_1: i32 = 20i32;
            ROTATION_3_2: i32 = 48i32;
            ROTATION_3_3: i32 = 41i32;
            ROTATION_3_4: i32 = 47i32;
            ROTATION_3_5: i32 = 28i32;
            ROTATION_3_6: i32 = 16i32;
            ROTATION_3_7: i32 = 25i32;
            ROTATION_4_0: i32 = 41i32;
            ROTATION_4_1: i32 = 9i32;
            ROTATION_4_2: i32 = 37i32;
            ROTATION_4_3: i32 = 31i32;
            ROTATION_4_4: i32 = 12i32;
            ROTATION_4_5: i32 = 47i32;
            ROTATION_4_6: i32 = 44i32;
            ROTATION_4_7: i32 = 30i32;
            ROTATION_5_0: i32 = 16i32;
            ROTATION_5_1: i32 = 34i32;
            ROTATION_5_2: i32 = 56i32;
            ROTATION_5_3: i32 = 51i32;
            ROTATION_5_4: i32 = 4i32;
            ROTATION_5_5: i32 = 53i32;
            ROTATION_5_6: i32 = 42i32;
            ROTATION_5_7: i32 = 41i32;
            ROTATION_6_0: i32 = 31i32;
            ROTATION_6_1: i32 = 44i32;
            ROTATION_6_2: i32 = 47i32;
            ROTATION_6_3: i32 = 46i32;
            ROTATION_6_4: i32 = 19i32;
            ROTATION_6_5: i32 = 42i32;
            ROTATION_6_6: i32 = 44i32;
            ROTATION_6_7: i32 = 25i32;
            ROTATION_7_0: i32 = 9i32;
            ROTATION_7_1: i32 = 48i32;
            ROTATION_7_2: i32 = 35i32;
            ROTATION_7_3: i32 = 52i32;
            ROTATION_7_4: i32 = 23i32;
            ROTATION_7_5: i32 = 31i32;
            ROTATION_7_6: i32 = 37i32;
            ROTATION_7_7: i32 = 20i32;
        }
        methods {
            virtual(5) fn DecryptBlock(block: __il::Gc<__il::Il2CppArray<u64>>, state: __il::Gc<__il::Il2CppArray<u64>>);
            virtual(4) fn EncryptBlock(block: __il::Gc<__il::Il2CppArray<u64>>, outWords: __il::Gc<__il::Il2CppArray<u64>>);
            ctor fn New(kw: __il::Gc<__il::Il2CppArray<u64>>, t: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn _ctor(kw: __il::Gc<__il::Il2CppArray<u64>>, t: __il::Gc<__il::Il2CppArray<u64>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+ThreefishEngine+Threefish256Cipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "ThreefishEngine/Threefish256Cipher", feature = "Org+BouncyCastle+Crypto+Engines+ThreefishEngine+Threefish256Cipher")]
    class ThreefishEngine_Threefish256Cipher: crate::Org::BouncyCastle::Crypto::Engines::ThreefishEngine_ThreefishCipher {
        consts {
            ROTATION_0_0: i32 = 14i32;
            ROTATION_0_1: i32 = 16i32;
            ROTATION_1_0: i32 = 52i32;
            ROTATION_1_1: i32 = 57i32;
            ROTATION_2_0: i32 = 23i32;
            ROTATION_2_1: i32 = 40i32;
            ROTATION_3_0: i32 = 5i32;
            ROTATION_3_1: i32 = 37i32;
            ROTATION_4_0: i32 = 25i32;
            ROTATION_4_1: i32 = 33i32;
            ROTATION_5_0: i32 = 46i32;
            ROTATION_5_1: i32 = 12i32;
            ROTATION_6_0: i32 = 58i32;
            ROTATION_6_1: i32 = 22i32;
            ROTATION_7_0: i32 = 32i32;
            ROTATION_7_1: i32 = 32i32;
        }
        methods {
            virtual(5) fn DecryptBlock(block: __il::Gc<__il::Il2CppArray<u64>>, state: __il::Gc<__il::Il2CppArray<u64>>);
            virtual(4) fn EncryptBlock(block: __il::Gc<__il::Il2CppArray<u64>>, outWords: __il::Gc<__il::Il2CppArray<u64>>);
            ctor fn New(kw: __il::Gc<__il::Il2CppArray<u64>>, t: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn _ctor(kw: __il::Gc<__il::Il2CppArray<u64>>, t: __il::Gc<__il::Il2CppArray<u64>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+ThreefishEngine+Threefish512Cipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "ThreefishEngine/Threefish512Cipher", feature = "Org+BouncyCastle+Crypto+Engines+ThreefishEngine+Threefish512Cipher")]
    class ThreefishEngine_Threefish512Cipher: crate::Org::BouncyCastle::Crypto::Engines::ThreefishEngine_ThreefishCipher {
        consts {
            ROTATION_0_0: i32 = 46i32;
            ROTATION_0_1: i32 = 36i32;
            ROTATION_0_2: i32 = 19i32;
            ROTATION_0_3: i32 = 37i32;
            ROTATION_1_0: i32 = 33i32;
            ROTATION_1_1: i32 = 27i32;
            ROTATION_1_2: i32 = 14i32;
            ROTATION_1_3: i32 = 42i32;
            ROTATION_2_0: i32 = 17i32;
            ROTATION_2_1: i32 = 49i32;
            ROTATION_2_2: i32 = 36i32;
            ROTATION_2_3: i32 = 39i32;
            ROTATION_3_0: i32 = 44i32;
            ROTATION_3_1: i32 = 9i32;
            ROTATION_3_2: i32 = 54i32;
            ROTATION_3_3: i32 = 56i32;
            ROTATION_4_0: i32 = 39i32;
            ROTATION_4_1: i32 = 30i32;
            ROTATION_4_2: i32 = 34i32;
            ROTATION_4_3: i32 = 24i32;
            ROTATION_5_0: i32 = 13i32;
            ROTATION_5_1: i32 = 50i32;
            ROTATION_5_2: i32 = 10i32;
            ROTATION_5_3: i32 = 17i32;
            ROTATION_6_0: i32 = 25i32;
            ROTATION_6_1: i32 = 29i32;
            ROTATION_6_2: i32 = 39i32;
            ROTATION_6_3: i32 = 43i32;
            ROTATION_7_0: i32 = 8i32;
            ROTATION_7_1: i32 = 35i32;
            ROTATION_7_2: i32 = 56i32;
            ROTATION_7_3: i32 = 22i32;
        }
        methods {
            virtual(5) fn DecryptBlock(block: __il::Gc<__il::Il2CppArray<u64>>, state: __il::Gc<__il::Il2CppArray<u64>>);
            virtual(4) fn EncryptBlock(block: __il::Gc<__il::Il2CppArray<u64>>, outWords: __il::Gc<__il::Il2CppArray<u64>>);
            ctor fn New(kw: __il::Gc<__il::Il2CppArray<u64>>, t: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn _ctor(kw: __il::Gc<__il::Il2CppArray<u64>>, t: __il::Gc<__il::Il2CppArray<u64>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+ThreefishEngine+ThreefishCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "ThreefishEngine/ThreefishCipher", feature = "Org+BouncyCastle+Crypto+Engines+ThreefishEngine+ThreefishCipher")]
    class ThreefishEngine_ThreefishCipher: __il::Il2CppObject, contract = ThreefishEngine_ThreefishCipher_Methods {
        fields {
            pub t: __il::Gc<__il::Il2CppArray<u64>>,
            pub kw: __il::Gc<__il::Il2CppArray<u64>>,
        }
        methods {
            abstract(5) fn DecryptBlock(block: __il::Gc<__il::Il2CppArray<u64>>, outWords: __il::Gc<__il::Il2CppArray<u64>>);
            abstract(4) fn EncryptBlock(block: __il::Gc<__il::Il2CppArray<u64>>, outWords: __il::Gc<__il::Il2CppArray<u64>>);
            ctor fn New(kw: __il::Gc<__il::Il2CppArray<u64>>, t: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn _ctor(kw: __il::Gc<__il::Il2CppArray<u64>>, t: __il::Gc<__il::Il2CppArray<u64>>) = ".ctor";
        }
    }
}
