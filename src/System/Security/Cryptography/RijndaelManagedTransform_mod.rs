use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RijndaelManagedTransform")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RijndaelManagedTransform", feature = "System+Security+Cryptography+RijndaelManagedTransform")]
    class RijndaelManagedTransform: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::System::Security::Cryptography::ICryptoTransform,
        }
        fields {
            pub m_cipherMode: crate::System::Security::Cryptography::CipherMode,
            pub m_paddingValue: crate::System::Security::Cryptography::PaddingMode,
            pub m_transformMode: crate::System::Security::Cryptography::RijndaelManagedTransformMode,
            pub m_blockSizeBits: i32,
            pub m_blockSizeBytes: i32,
            pub m_inputBlockSize: i32,
            pub m_outputBlockSize: i32,
            pub m_encryptKeyExpansion: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_decryptKeyExpansion: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_Nr: i32,
            pub m_Nb: i32,
            pub m_Nk: i32,
            pub m_encryptindex: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_decryptindex: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_IV: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_lastBlockBuffer: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_depadBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_shiftRegister: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Dec(decryptindex: __il::Gc<__il::Il2CppObject>, decryptKeyExpansion: __il::Gc<__il::Il2CppObject>, iT: __il::Gc<__il::Il2CppObject>, iTF: __il::Gc<__il::Il2CppObject>, work: __il::Gc<__il::Il2CppObject>, temp: __il::Gc<__il::Il2CppObject>);
            inst fn DecryptData(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32, outputBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, outputOffset: i32, paddingMode: crate::System::Security::Cryptography::PaddingMode, fLast: bool) -> i32;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn Enc(encryptindex: __il::Gc<__il::Il2CppObject>, encryptKeyExpansion: __il::Gc<__il::Il2CppObject>, T: __il::Gc<__il::Il2CppObject>, TF: __il::Gc<__il::Il2CppObject>, work: __il::Gc<__il::Il2CppObject>, temp: __il::Gc<__il::Il2CppObject>);
            inst fn EncryptData(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32, outputBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, outputOffset: i32, paddingMode: crate::System::Security::Cryptography::PaddingMode, fLast: bool) -> i32;
            inst fn GenerateKeyExpansion(rgbKey: __il::Gc<__il::Il2CppArray<u8>>);
            static fn MulX(x: i32) -> i32;
            ctor fn New(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, mode: crate::System::Security::Cryptography::CipherMode, rgbIV: __il::Gc<__il::Il2CppArray<u8>>, blockSize: i32, feedbackSize: i32, PaddingValue: crate::System::Security::Cryptography::PaddingMode, transformMode: crate::System::Security::Cryptography::RijndaelManagedTransformMode);
            inst fn Reset();
            static fn SubWord(a: i32) -> i32;
            inst fn TransformBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32, outputBuffer: __il::Gc<__il::Il2CppArray<u8>>, outputOffset: i32) -> i32;
            inst fn TransformFinalBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, mode: crate::System::Security::Cryptography::CipherMode, rgbIV: __il::Gc<__il::Il2CppArray<u8>>, blockSize: i32, feedbackSize: i32, PaddingValue: crate::System::Security::Cryptography::PaddingMode, transformMode: crate::System::Security::Cryptography::RijndaelManagedTransformMode) = ".ctor";
            inst fn get_CanTransformMultipleBlocks() -> bool;
            inst fn get_InputBlockSize() -> i32;
            inst fn get_OutputBlockSize() -> i32;
            static fn rot1(val: i32) -> i32;
            static fn rot2(val: i32) -> i32;
            static fn rot3(val: i32) -> i32;
        }
    }
}
