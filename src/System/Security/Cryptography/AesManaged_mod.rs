use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+AesManaged")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "AesManaged", feature = "System+Security+Cryptography+AesManaged")]
    class AesManaged: crate::System::Security::Cryptography::Aes {
        fields {
            pub m_rijndael: __il::Gc<crate::System::Security::Cryptography::RijndaelManaged>,
        }
        methods {
            virtual(22) fn CreateDecryptor_0() -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateDecryptor";
            virtual(23) fn CreateDecryptor_Il2CppArray_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateDecryptor";
            virtual(20) fn CreateEncryptor_0() -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateEncryptor";
            virtual(21) fn CreateEncryptor_Il2CppArray_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateEncryptor";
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
