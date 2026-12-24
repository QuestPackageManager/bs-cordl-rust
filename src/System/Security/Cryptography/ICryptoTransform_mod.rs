use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+ICryptoTransform")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "ICryptoTransform", feature = "System+Security+Cryptography+ICryptoTransform")]
    interface ICryptoTransform, contract = ICryptoTransform_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(3) fn TransformBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32, outputBuffer: __il::Gc<__il::Il2CppArray<u8>>, outputOffset: i32) -> i32;
            virtual(4) fn TransformFinalBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn get_CanTransformMultipleBlocks() -> bool;
            virtual(0) fn get_InputBlockSize() -> i32;
            virtual(1) fn get_OutputBlockSize() -> i32;
        }
    }
}
