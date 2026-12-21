use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RNGCryptoServiceProvider")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RNGCryptoServiceProvider", feature = "System+Security+Cryptography+RNGCryptoServiceProvider")]
    class RNGCryptoServiceProvider: crate::System::Security::Cryptography::RandomNumberGenerator {
        fields {
            pub _handle: crate::System::IntPtr,
        }
        methods {
            inst fn Check();
            virtual(5) fn Dispose(disposing: bool);
            virtual(1) fn Finalize();
            virtual(6) fn GetBytes(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            static fn RngClose(handle: crate::System::IntPtr);
            static fn RngGetBytes(handle: crate::System::IntPtr, data: __il::Gc<__il::Il2CppObject>, data_length: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn RngInitialize(seed: __il::Gc<__il::Il2CppObject>, seed_length: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn RngOpen() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
