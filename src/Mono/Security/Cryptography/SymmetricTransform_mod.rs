use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+SymmetricTransform")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "SymmetricTransform", feature = "Mono+Security+Cryptography+SymmetricTransform")]
    class SymmetricTransform: __il::Il2CppObject, contract = SymmetricTransform_Methods {
        implements {
            crate::System::IDisposable,
            crate::System::Security::Cryptography::ICryptoTransform,
        }
        fields {
            pub algo: __il::Gc<crate::System::Security::Cryptography::SymmetricAlgorithm>,
            pub encrypt: bool,
            pub BlockSizeByte: i32,
            pub temp: __il::Gc<__il::Il2CppArray<u8>>,
            pub temp2: __il::Gc<__il::Il2CppArray<u8>>,
            pub workBuff: __il::Gc<__il::Il2CppArray<u8>>,
            pub workout: __il::Gc<__il::Il2CppArray<u8>>,
            pub padmode: crate::System::Security::Cryptography::PaddingMode,
            pub FeedBackByte: i32,
            pub m_disposed: bool,
            pub lastBlock: bool,
            pub _rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>,
        }
        methods {
            virtual(16) fn CBC(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(17) fn CFB(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(19) fn CTS(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn CheckInput(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32);
            virtual(10) fn Dispose(disposing: bool);
            abstract(15) fn ECB(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(22) fn FinalDecrypt(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(21) fn FinalEncrypt(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn Finalize();
            inst fn InternalTransformBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32, outputBuffer: __il::Gc<__il::Il2CppArray<u8>>, outputOffset: i32) -> i32;
            ctor fn New(symmAlgo: __il::Gc<crate::System::Security::Cryptography::SymmetricAlgorithm>, encryption: bool, rgbIV: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(18) fn OFB(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Random(buffer: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32);
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn ThrowBadPaddingException(padding: crate::System::Security::Cryptography::PaddingMode, length: i32, position: i32);
            virtual(14) fn Transform(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(20) fn TransformBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32, outputBuffer: __il::Gc<__il::Il2CppArray<u8>>, outputOffset: i32) -> i32;
            virtual(23) fn TransformFinalBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(symmAlgo: __il::Gc<crate::System::Security::Cryptography::SymmetricAlgorithm>, encryption: bool, rgbIV: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(11) fn get_CanTransformMultipleBlocks() -> bool;
            virtual(12) fn get_InputBlockSize() -> i32;
            inst fn get_KeepLastBlock() -> bool;
            virtual(13) fn get_OutputBlockSize() -> i32;
        }
    }
}
