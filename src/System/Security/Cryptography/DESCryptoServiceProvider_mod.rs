use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+DESCryptoServiceProvider")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DESCryptoServiceProvider", feature = "System+Security+Cryptography+DESCryptoServiceProvider")]
    class DESCryptoServiceProvider: crate::System::Security::Cryptography::DES {
        methods {
            virtual(23) fn CreateDecryptor(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, rgbIV: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>;
            virtual(21) fn CreateEncryptor(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, rgbIV: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>;
            virtual(25) fn GenerateIV();
            virtual(24) fn GenerateKey();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
