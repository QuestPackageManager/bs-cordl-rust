use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+CcmBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "CcmBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+CcmBlockCipher")]
    class CcmBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher,
            crate::Org::BouncyCastle::Crypto::Modes::IAeadCipher,
        }
        fields {
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub macBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub forEncryption: bool,
            pub nonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub initialAssociatedText: __il::Gc<__il::Il2CppArray<u8>>,
            pub macSize: i32,
            pub keyParam: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>,
            pub associatedText: __il::Gc<crate::System::IO::MemoryStream>,
            pub data: __il::Gc<crate::System::IO::MemoryStream>,
        }
        methods {
            inst fn CalculateMac(data: __il::Gc<__il::Il2CppArray<u8>>, dataOff: i32, dataLen: i32, macBlock: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            virtual(25) fn DoFinal(outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetAssociatedTextLength() -> i32;
            virtual(20) fn GetBlockSize() -> i32;
            virtual(27) fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetMacSize(forEncryption: bool, requestedMacBits: i32) -> i32;
            virtual(29) fn GetOutputSize(len: i32) -> i32;
            virtual(17) fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(28) fn GetUpdateOutputSize(len: i32) -> i32;
            inst fn HasAssociatedText() -> bool;
            virtual(18) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            virtual(21) fn ProcessAadByte(input: u8);
            virtual(22) fn ProcessAadBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(23) fn ProcessByte(input: u8, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(24) fn ProcessBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(31) fn ProcessPacket_Il2CppArray_i32_1(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessPacket";
            virtual(30) fn ProcessPacket_Il2CppArray_i32_i32_0(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "ProcessPacket";
            virtual(26) fn Reset();
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            virtual(19) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
