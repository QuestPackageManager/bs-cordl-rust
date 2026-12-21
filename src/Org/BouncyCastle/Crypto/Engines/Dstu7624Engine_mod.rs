use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+Dstu7624Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "Dstu7624Engine", feature = "Org+BouncyCastle+Crypto+Engines+Dstu7624Engine")]
    class Dstu7624Engine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockCipher,
        }
        fields {
            pub internalState: __il::Gc<__il::Il2CppArray<u64>>,
            pub workingKey: __il::Gc<__il::Il2CppArray<u64>>,
            pub roundKeys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u64>>>>,
            pub wordsInBlock: i32,
            pub wordsInKey: i32,
            pub roundsAmount: i32,
            pub forEncryption: bool,
        }
        consts {
            ROUNDS_128: i32 = 10i32;
            ROUNDS_256: i32 = 14i32;
            ROUNDS_512: i32 = 18i32;
            mdsInvMatrix: u64 = 14616231584692868525u64;
            mdsMatrix: u64 = 290207332435296513u64;
        }
        methods {
            inst fn AddRoundKey(round: i32);
            inst fn DecryptBlock_128(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn DecryptionRound();
            inst fn EncryptBlock_128(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn EncryptionRound();
            virtual(13) fn GetBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn InvShiftRows();
            inst fn InvSubBytes();
            static fn MixColumn(c: u64) -> u64;
            static fn MixColumnInv(c: u64) -> u64;
            inst fn MixColumns();
            inst fn MixColumnsInv();
            static fn MulX(n: u64) -> u64;
            static fn MulX2(n: u64) -> u64;
            ctor fn New(blockSizeBits: i32);
            virtual(11) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(15) fn Reset();
            static fn Rotate(n: i32, x: u64) -> u64;
            inst fn RotateLeft(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn ShiftRows();
            inst fn SubBytes();
            inst fn SubRoundKey(round: i32);
            inst fn WorkingKeyExpandEven(workingKey: __il::Gc<__il::Il2CppArray<u64>>, tempKey: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn WorkingKeyExpandKT(workingKey: __il::Gc<__il::Il2CppArray<u64>>, tempKeys: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn WorkingKeyExpandOdd();
            inst fn XorRoundKey(round: i32);
            inst fn _ctor(blockSizeBits: i32) = ".ctor";
            virtual(12) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
