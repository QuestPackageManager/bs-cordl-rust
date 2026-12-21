use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+AesCryptoServiceProvider")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "AesCryptoServiceProvider", feature = "System+Security+Cryptography+AesCryptoServiceProvider")]
    class AesCryptoServiceProvider: crate::System::Security::Cryptography::Aes {
        methods {
            virtual(22) fn CreateDecryptor_1() -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateDecryptor";
            virtual(23) fn CreateDecryptor_Il2CppArray_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateDecryptor";
            virtual(20) fn CreateEncryptor_1() -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateEncryptor";
            virtual(21) fn CreateEncryptor_Il2CppArray_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateEncryptor";
            virtual(5) fn Dispose(disposing: bool);
            virtual(25) fn GenerateIV();
            virtual(24) fn GenerateKey();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_FeedbackSize() -> i32;
            virtual(9) fn get_IV() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(11) fn get_Key() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(14) fn get_KeySize() -> i32;
            virtual(16) fn get_Mode() -> crate::System::Security::Cryptography::CipherMode;
            virtual(18) fn get_Padding() -> crate::System::Security::Cryptography::PaddingMode;
            virtual(10) fn set_IV(value: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(12) fn set_Key(value: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(15) fn set_KeySize(value: i32);
            virtual(17) fn set_Mode(value: crate::System::Security::Cryptography::CipherMode);
            virtual(19) fn set_Padding(value: crate::System::Security::Cryptography::PaddingMode);
        }
    }
}
