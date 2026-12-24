use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+HashAlgorithm")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "HashAlgorithm", feature = "System+Security+Cryptography+HashAlgorithm")]
    class HashAlgorithm: __il::Il2CppObject, contract = HashAlgorithm_Methods {
        implements {
            crate::System::IDisposable,
            crate::System::Security::Cryptography::ICryptoTransform,
        }
        fields {
            pub _disposed: bool,
            pub HashSizeValue: i32,
            pub HashValue: __il::Gc<__il::Il2CppArray<u8>>,
            pub State: i32,
        }
        methods {
            inst fn CaptureHashCodeAndReinitialize() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Clear();
            inst fn ComputeHash_Il2CppArray0(buffer: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "ComputeHash";
            inst fn ComputeHash_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "ComputeHash";
            inst fn ComputeHash_Stream2(inputStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<__il::Il2CppArray<u8>> = "ComputeHash";
            static fn Create(hashName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>;
            inst fn Dispose_0() = "Dispose";
            virtual(12) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            abstract(16) fn HashCore(array: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            abstract(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            abstract(18) fn Initialize();
            ctor fn New();
            inst fn TransformBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32, outputBuffer: __il::Gc<__il::Il2CppArray<u8>>, outputOffset: i32) -> i32;
            inst fn TransformFinalBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ValidateTransformBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32);
            inst fn _ctor() = ".ctor";
            virtual(15) fn get_CanTransformMultipleBlocks() -> bool;
            virtual(11) fn get_Hash() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn get_HashSize() -> i32;
            virtual(13) fn get_InputBlockSize() -> i32;
            virtual(14) fn get_OutputBlockSize() -> i32;
        }
    }
}
