use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RijndaelManaged")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RijndaelManaged", feature = "System+Security+Cryptography+RijndaelManaged")]
    class RijndaelManaged: crate::System::Security::Cryptography::Rijndael {
        methods {
            virtual(23) fn CreateDecryptor(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, rgbIV: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>;
            virtual(21) fn CreateEncryptor(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, rgbIV: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>;
            virtual(25) fn GenerateIV();
            virtual(24) fn GenerateKey();
            ctor fn New();
            inst fn NewEncryptor(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, mode: crate::System::Security::Cryptography::CipherMode, rgbIV: __il::Gc<__il::Il2CppArray<u8>>, feedbackSize: i32, encryptMode: crate::System::Security::Cryptography::RijndaelManagedTransformMode) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>;
            inst fn _ctor() = ".ctor";
        }
    }
}
