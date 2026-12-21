use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+ChaCha20Poly1305")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "ChaCha20Poly1305", feature = "Org+BouncyCastle+Crypto+Modes+ChaCha20Poly1305")]
    class ChaCha20Poly1305: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::IAeadCipher,
        }
        fields {
            pub mChacha20: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::ChaCha7539Engine>,
            pub mPoly1305: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub mKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub mNonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub mBuf: __il::Gc<__il::Il2CppArray<u8>>,
            pub mMac: __il::Gc<__il::Il2CppArray<u8>>,
            pub mInitialAad: __il::Gc<__il::Il2CppArray<u8>>,
            pub mAadCount: u64,
            pub mDataCount: u64,
            pub mState: crate::Org::BouncyCastle::Crypto::Modes::ChaCha20Poly1305_State,
            pub mBufPos: i32,
        }
        consts {
            AadLimit: u64 = 18446744073709551615u64;
            BufSize: i32 = 64i32;
            DataLimit: u64 = 274877906880u64;
            KeySize: i32 = 32i32;
            MacSize: i32 = 16i32;
            NonceSize: i32 = 12i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Modes+ChaCha20Poly1305+State")]
            pub State = crate::Org::BouncyCastle::Crypto::Modes::ChaCha20Poly1305_State;
        }
        methods {
            inst fn CheckAad();
            inst fn CheckData();
            virtual(23) fn DoFinal(outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn FinishAad(nextState: crate::Org::BouncyCastle::Crypto::Modes::ChaCha20Poly1305_State);
            inst fn FinishData(nextState: crate::Org::BouncyCastle::Crypto::Modes::ChaCha20Poly1305_State);
            virtual(24) fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(17) fn GetOutputSize(len: i32) -> i32;
            virtual(18) fn GetUpdateOutputSize(len: i32) -> i32;
            inst fn IncrementCount(count: u64, increment: u32, limit: u64) -> u64;
            virtual(16) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn InitMac();
            ctor fn New_0();
            ctor fn New_IMac1(poly1305: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>);
            inst fn PadMac(count: u64);
            virtual(19) fn ProcessAadByte(input: u8);
            virtual(20) fn ProcessAadBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(21) fn ProcessByte(input: u8, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(22) fn ProcessBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn ProcessData(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(25) fn Reset_0() = "Reset";
            inst fn Reset__cordl_bool__cordl_bool1(clearMac: bool, resetCipher: bool) = "Reset";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IMac1(poly1305: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>) = ".ctor";
            virtual(15) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+ChaCha20Poly1305+State")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "ChaCha20Poly1305/State")]
    enum ChaCha20Poly1305_State: i32 {
        DecAad = 6i32,
        DecData = 7i32,
        DecFinal = 8i32,
        DecInit = 5i32,
        EncAad = 2i32,
        EncData = 3i32,
        EncFinal = 4i32,
        EncInit = 1i32,
        Uninitialized = 0i32,
    }
}
