use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+GcmBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "GcmBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+GcmBlockCipher")]
    class GcmBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher,
            crate::Org::BouncyCastle::Crypto::Modes::IAeadCipher,
        }
        fields {
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub multiplier: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::Gcm::IGcmMultiplier>,
            pub exp: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::Gcm::IGcmExponentiator>,
            pub forEncryption: bool,
            pub initialised: bool,
            pub macSize: i32,
            pub lastKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub nonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub initialAssociatedText: __il::Gc<__il::Il2CppArray<u8>>,
            pub H: __il::Gc<__il::Il2CppArray<u8>>,
            pub J0: __il::Gc<__il::Il2CppArray<u8>>,
            pub bufBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub macBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub S: __il::Gc<__il::Il2CppArray<u8>>,
            pub S_at: __il::Gc<__il::Il2CppArray<u8>>,
            pub S_atPre: __il::Gc<__il::Il2CppArray<u8>>,
            pub counter: __il::Gc<__il::Il2CppArray<u8>>,
            pub blocksRemaining: u32,
            pub bufOff: i32,
            pub totalLength: u64,
            pub atBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub atBlockPos: i32,
            pub atLength: u64,
            pub atLengthPre: u64,
        }
        consts {
            BlockSize: i32 = 16i32;
        }
        methods {
            inst fn CheckStatus();
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(18) fn GetBlockSize() -> i32;
            virtual(20) fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetNextCtrBlock(block: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(21) fn GetOutputSize(len: i32) -> i32;
            inst fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(22) fn GetUpdateOutputSize(len: i32) -> i32;
            virtual(19) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn InitCipher();
            ctor fn New_IBlockCipher0(c: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            ctor fn New_IGcmMultiplier1(c: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, m: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::Gcm::IGcmMultiplier>);
            virtual(23) fn ProcessAadByte(input: u8);
            virtual(24) fn ProcessAadBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn ProcessBlock(buf: __il::Gc<__il::Il2CppArray<u8>>, bufOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(25) fn ProcessByte(input: u8, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(26) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn ProcessPartial(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(27) fn Reset_0() = "Reset";
            inst fn Reset__cordl_bool1(clearMac: bool) = "Reset";
            inst fn _ctor_IBlockCipher0(c: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            inst fn _ctor_IGcmMultiplier1(c: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, m: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::Gcm::IGcmMultiplier>) = ".ctor";
            inst fn gHASH(Y: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>, len: i32);
            inst fn gHASHBlock_Il2CppArray_Il2CppArray0(Y: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>) = "gHASHBlock";
            inst fn gHASHBlock_i32_1(Y: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "gHASHBlock";
            inst fn gHASHPartial(Y: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(17) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
