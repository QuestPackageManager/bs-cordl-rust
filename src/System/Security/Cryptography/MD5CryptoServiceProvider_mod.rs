use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+MD5CryptoServiceProvider")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "MD5CryptoServiceProvider", feature = "System+Security+Cryptography+MD5CryptoServiceProvider")]
    class MD5CryptoServiceProvider: crate::System::Security::Cryptography::MD5 {
        fields {
            pub _H: __il::Gc<__il::Il2CppArray<u32>>,
            pub buff: __il::Gc<__il::Il2CppArray<u32>>,
            pub count: u64,
            pub _ProcessingBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _ProcessingBufferCount: i32,
        }
        methods {
            inst fn AddLength(length: u64, buffer: __il::Gc<__il::Il2CppArray<u8>>, position: i32);
            virtual(12) fn Dispose(disposing: bool);
            virtual(1) fn Finalize();
            virtual(16) fn HashCore(rgb: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Initialize();
            ctor fn New();
            inst fn ProcessBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32);
            inst fn ProcessFinalBlock(inputBuffer: __il::Gc<__il::Il2CppArray<u8>>, inputOffset: i32, inputCount: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
