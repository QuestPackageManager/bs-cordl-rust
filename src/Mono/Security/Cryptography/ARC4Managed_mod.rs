use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+ARC4Managed")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "ARC4Managed", feature = "Mono+Security+Cryptography+ARC4Managed")]
    class ARC4Managed: crate::Mono::Security::Cryptography::RC4 {
        implements {
            crate::System::IDisposable,
            crate::System::Security::Cryptography::ICryptoTransform,
        }
        fields {
            pub key: __il::Gc<__il::Il2CppArray<u8>>,
            pub state: __il::Gc<__il::Il2CppArray<u8>>,
            pub x: u8,
            pub y: u8,
            pub m_disposed: bool,
        }
        methods {
            inst fn CheckInput(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32);
            virtual(23) fn CreateDecryptor(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, rgvIV: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>;
            virtual(21) fn CreateEncryptor(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, rgvIV: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>;
            virtual(5) fn Dispose(disposing: bool);
            virtual(1) fn Finalize();
            virtual(25) fn GenerateIV();
            virtual(24) fn GenerateKey();
            inst fn InternalTransformBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32, outputBuffer: __il::Gc<__il::Il2CppArray<u8>>, outputOffset: i32) -> i32;
            inst fn KeySetup(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            inst fn TransformBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32, outputBuffer: __il::Gc<__il::Il2CppArray<u8>>, outputOffset: i32) -> i32;
            inst fn TransformFinalBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
            inst fn get_CanTransformMultipleBlocks() -> bool;
            inst fn get_InputBlockSize() -> i32;
            virtual(11) fn get_Key() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_OutputBlockSize() -> i32;
            virtual(12) fn set_Key(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
