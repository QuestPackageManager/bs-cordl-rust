use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+CamelliaLightEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "CamelliaLightEngine", feature = "Org+BouncyCastle+Crypto+Engines+CamelliaLightEngine")]
    class CamelliaLightEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub initialised: bool,
            pub _keyis128: bool,
            pub subkey: __il::Gc<__il::Il2CppArray<u32>>,
            pub kw: __il::Gc<__il::Il2CppArray<u32>>,
            pub ke: __il::Gc<__il::Il2CppArray<u32>>,
            pub state: __il::Gc<__il::Il2CppArray<u32>>,
        }
        consts {
            BLOCK_SIZE: i32 = 16i32;
        }
        methods {
            virtual(12) fn GetBlockSize() -> i32;
            virtual(13) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(14) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            inst fn _ctor() = ".ctor";
            static fn bytes2uint(src: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> u32;
            inst fn camelliaF2(s: __il::Gc<__il::Il2CppArray<u32>>, skey: __il::Gc<__il::Il2CppArray<u32>>, keyoff: i32);
            inst fn camelliaFLs(s: __il::Gc<__il::Il2CppArray<u32>>, fkey: __il::Gc<__il::Il2CppArray<u32>>, keyoff: i32);
            static fn decroldq(rot: i32, ki: __il::Gc<__il::Il2CppArray<u32>>, ioff: i32, ko: __il::Gc<__il::Il2CppArray<u32>>, ooff: i32);
            static fn decroldqo32(rot: i32, ki: __il::Gc<__il::Il2CppArray<u32>>, ioff: i32, ko: __il::Gc<__il::Il2CppArray<u32>>, ooff: i32);
            virtual(10) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_IsPartialBlockOkay() -> bool;
            inst fn lRot8(v: u8, rot: i32) -> u8;
            static fn leftRotate(x: u32, s: i32) -> u32;
            inst fn processBlock128(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn processBlock192or256(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            static fn rightRotate(x: u32, s: i32) -> u32;
            static fn roldq(rot: i32, ki: __il::Gc<__il::Il2CppArray<u32>>, ioff: i32, ko: __il::Gc<__il::Il2CppArray<u32>>, ooff: i32);
            static fn roldqo32(rot: i32, ki: __il::Gc<__il::Il2CppArray<u32>>, ioff: i32, ko: __il::Gc<__il::Il2CppArray<u32>>, ooff: i32);
            inst fn sbox2(x: i32) -> u32;
            inst fn sbox3(x: i32) -> u32;
            inst fn sbox4(x: i32) -> u32;
            inst fn setKey(forEncryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>);
            static fn uint2bytes(word: u32, dst: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
        }
    }
}
