use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+TwofishEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "TwofishEngine", feature = "Org+BouncyCastle+Crypto+Engines+TwofishEngine")]
    class TwofishEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub encrypting: bool,
            pub gMDS0: __il::Gc<__il::Il2CppArray<i32>>,
            pub gMDS1: __il::Gc<__il::Il2CppArray<i32>>,
            pub gMDS2: __il::Gc<__il::Il2CppArray<i32>>,
            pub gMDS3: __il::Gc<__il::Il2CppArray<i32>>,
            pub gSubKeys: __il::Gc<__il::Il2CppArray<i32>>,
            pub gSBox: __il::Gc<__il::Il2CppArray<i32>>,
            pub k64Cnt: i32,
            pub workingKey: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            BLOCK_SIZE: i32 = 16i32;
            GF256_FDBK: i32 = 361i32;
            GF256_FDBK_2: i32 = 180i32;
            GF256_FDBK_4: i32 = 90i32;
            INPUT_WHITEN: i32 = 0i32;
            MAX_KEY_BITS: i32 = 256i32;
            MAX_ROUNDS: i32 = 16i32;
            OUTPUT_WHITEN: i32 = 4i32;
            P_00: i32 = 1i32;
            P_01: i32 = 0i32;
            P_02: i32 = 0i32;
            P_03: i32 = 1i32;
            P_04: i32 = 1i32;
            P_10: i32 = 0i32;
            P_11: i32 = 0i32;
            P_12: i32 = 1i32;
            P_13: i32 = 1i32;
            P_14: i32 = 0i32;
            P_20: i32 = 1i32;
            P_21: i32 = 1i32;
            P_22: i32 = 0i32;
            P_23: i32 = 0i32;
            P_24: i32 = 0i32;
            P_30: i32 = 0i32;
            P_31: i32 = 1i32;
            P_32: i32 = 1i32;
            P_33: i32 = 0i32;
            P_34: i32 = 1i32;
            ROUNDS: i32 = 16i32;
            ROUND_SUBKEYS: i32 = 8i32;
            RS_GF_FDBK: i32 = 333i32;
            SK_BUMP: i32 = 16843009i32;
            SK_ROTL: i32 = 9i32;
            SK_STEP: i32 = 33686018i32;
            TOTAL_SUBKEYS: i32 = 40i32;
        }
        methods {
            inst fn Bits32ToBytes(inData: i32, b: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn BytesTo32Bits(b: __il::Gc<__il::Il2CppArray<u8>>, p: i32) -> i32;
            inst fn DecryptBlock(src: __il::Gc<__il::Il2CppArray<u8>>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<u8>>, dstIndex: i32);
            inst fn EncryptBlock(src: __il::Gc<__il::Il2CppArray<u8>>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<u8>>, dstIndex: i32);
            inst fn F32(x: i32, k32: __il::Gc<__il::Il2CppArray<i32>>) -> i32;
            inst fn Fe32_0(x: i32) -> i32;
            inst fn Fe32_3(x: i32) -> i32;
            inst fn GetBlockSize() -> i32;
            inst fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn LFSR1(x: i32) -> i32;
            inst fn LFSR2(x: i32) -> i32;
            inst fn M_b0(x: i32) -> i32;
            inst fn M_b1(x: i32) -> i32;
            inst fn M_b2(x: i32) -> i32;
            inst fn M_b3(x: i32) -> i32;
            inst fn Mx_X(x: i32) -> i32;
            inst fn Mx_Y(x: i32) -> i32;
            ctor fn New();
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn RS_MDS_Encode(k0: i32, k1: i32) -> i32;
            inst fn RS_rem(x: i32) -> i32;
            inst fn Reset();
            inst fn SetKey(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor() = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
