use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+KCcmBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "KCcmBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+KCcmBlockCipher")]
    class KCcmBlockCipher: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher,
            crate::Org::BouncyCastle::Crypto::Modes::IAeadCipher,
        }
        fields {
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub macSize: i32,
            pub forEncryption: bool,
            pub initialAssociatedText: __il::Gc<__il::Il2CppArray<u8>>,
            pub mac: __il::Gc<__il::Il2CppArray<u8>>,
            pub macBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub nonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub G1: __il::Gc<__il::Il2CppArray<u8>>,
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub s: __il::Gc<__il::Il2CppArray<u8>>,
            pub counter: __il::Gc<__il::Il2CppArray<u8>>,
            pub associatedText: __il::Gc<crate::System::IO::MemoryStream>,
            pub data: __il::Gc<crate::System::IO::MemoryStream>,
            pub Nb_: i32,
        }
        methods {
            inst fn CalculateMac(authText: __il::Gc<__il::Il2CppArray<u8>>, authOff: i32, len: i32);
            virtual(25) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(19) fn GetBlockSize() -> i32;
            virtual(26) fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(28) fn GetOutputSize(len: i32) -> i32;
            virtual(20) fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(27) fn GetUpdateOutputSize(len: i32) -> i32;
            virtual(17) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_IBlockCipher0(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            ctor fn New_i32_1(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, Nb: i32);
            inst fn ProcessAAD(assocText: __il::Gc<__il::Il2CppArray<u8>>, assocOff: i32, assocLen: i32, dataLen: i32);
            virtual(21) fn ProcessAadByte(input: u8);
            virtual(22) fn ProcessAadBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(23) fn ProcessByte(input: u8, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(24) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn ProcessPacket(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(29) fn Reset();
            inst fn _ctor_IBlockCipher0(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            inst fn _ctor_i32_1(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, Nb: i32) = ".ctor";
            inst fn getFlag(authTextPresents: bool, macSize: i32) -> u8;
            virtual(18) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn intToBytes(num: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn setNb(Nb: i32);
        }
    }
}
