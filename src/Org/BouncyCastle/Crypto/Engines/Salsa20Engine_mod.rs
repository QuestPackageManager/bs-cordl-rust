use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+Salsa20Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "Salsa20Engine", feature = "Org+BouncyCastle+Crypto+Engines+Salsa20Engine")]
    class Salsa20Engine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IStreamCipher,
        }
        fields {
            pub rounds: i32,
            pub index: i32,
            pub engineState: __il::Gc<__il::Il2CppArray<u32>>,
            pub x: __il::Gc<__il::Il2CppArray<u32>>,
            pub keyStream: __il::Gc<__il::Il2CppArray<u8>>,
            pub initialised: bool,
            pub cW0: u32,
            pub cW1: u32,
            pub cW2: u32,
        }
        consts {
            StateSize: i32 = 16i32;
        }
        methods {
            virtual(13) fn AdvanceCounter();
            virtual(18) fn GenerateKeyStream(output: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(9) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn LimitExceeded_0() -> bool = "LimitExceeded";
            inst fn LimitExceeded_u32_1(len: u32) -> bool = "LimitExceeded";
            ctor fn New_0();
            ctor fn New_i32_1(rounds: i32);
            inst fn PackTauOrSigma(keyLength: i32, state: __il::Gc<__il::Il2CppArray<u32>>, stateOffset: i32);
            virtual(14) fn ProcessBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(15) fn Reset();
            virtual(16) fn ResetCounter();
            inst fn ResetLimitCounter();
            virtual(12) fn ReturnByte(input: u8) -> u8;
            static fn SalsaCore(rounds: i32, input: __il::Gc<__il::Il2CppArray<u32>>, x: __il::Gc<__il::Il2CppArray<u32>>);
            virtual(17) fn SetKey(keyBytes: __il::Gc<__il::Il2CppArray<u8>>, ivBytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(rounds: i32) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NonceSize() -> i32;
        }
    }
}
