use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+OcbBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "OcbBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+OcbBlockCipher")]
    class OcbBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher,
            crate::Org::BouncyCastle::Crypto::Modes::IAeadCipher,
        }
        fields {
            pub hashCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub mainCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub forEncryption: bool,
            pub macSize: i32,
            pub initialAssociatedText: __il::Gc<__il::Il2CppArray<u8>>,
            pub L: __il::Gc<crate::System::Collections::IList>,
            pub L_Asterisk: __il::Gc<__il::Il2CppArray<u8>>,
            pub L_Dollar: __il::Gc<__il::Il2CppArray<u8>>,
            pub KtopInput: __il::Gc<__il::Il2CppArray<u8>>,
            pub Stretch: __il::Gc<__il::Il2CppArray<u8>>,
            pub OffsetMAIN_0: __il::Gc<__il::Il2CppArray<u8>>,
            pub hashBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub mainBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub hashBlockPos: i32,
            pub mainBlockPos: i32,
            pub hashBlockCount: i64,
            pub mainBlockCount: i64,
            pub OffsetHASH: __il::Gc<__il::Il2CppArray<u8>>,
            pub Sum: __il::Gc<__il::Il2CppArray<u8>>,
            pub OffsetMAIN: __il::Gc<__il::Il2CppArray<u8>>,
            pub Checksum: __il::Gc<__il::Il2CppArray<u8>>,
            pub macBlock: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            BLOCK_SIZE: i32 = 16i32;
        }
        methods {
            virtual(31) fn Clear(bs: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(29) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(21) fn GetBlockSize() -> i32;
            virtual(32) fn GetLSub(n: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(22) fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(23) fn GetOutputSize(len: i32) -> i32;
            virtual(17) fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(24) fn GetUpdateOutputSize(len: i32) -> i32;
            virtual(19) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(hashCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, mainCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            static fn OCB_double(block: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn OCB_extend(block: __il::Gc<__il::Il2CppArray<u8>>, pos: i32);
            static fn OCB_ntz(x: i64) -> i32;
            virtual(25) fn ProcessAadByte(input: u8);
            virtual(26) fn ProcessAadBytes(input: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(27) fn ProcessByte(input: u8, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(28) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(33) fn ProcessHashBlock();
            virtual(34) fn ProcessMainBlock(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(20) fn ProcessNonce(N: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            virtual(30) fn Reset_0() = "Reset";
            virtual(35) fn Reset__cordl_bool1(clearMac: bool) = "Reset";
            static fn ShiftLeft(block: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            virtual(36) fn UpdateHASH(LSub: __il::Gc<__il::Il2CppArray<u8>>);
            static fn Xor(block: __il::Gc<__il::Il2CppArray<u8>>, val: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(hashCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, mainCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            virtual(18) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
