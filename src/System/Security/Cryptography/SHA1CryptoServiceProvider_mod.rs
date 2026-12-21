use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SHA1CryptoServiceProvider")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SHA1CryptoServiceProvider", feature = "System+Security+Cryptography+SHA1CryptoServiceProvider")]
    class SHA1CryptoServiceProvider: crate::System::Security::Cryptography::SHA1 {
        fields {
            pub sha: __il::Gc<crate::System::Security::Cryptography::SHA1Internal>,
        }
        methods {
            virtual(12) fn Dispose(disposing: bool);
            virtual(1) fn Finalize();
            virtual(16) fn HashCore(rgb: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Initialize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
