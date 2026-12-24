use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SymmetricAlgorithm")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SymmetricAlgorithm", feature = "System+Security+Cryptography+SymmetricAlgorithm")]
    class SymmetricAlgorithm: __il::Il2CppObject, contract = SymmetricAlgorithm_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub BlockSizeValue: i32,
            pub FeedbackSizeValue: i32,
            pub IVValue: __il::Gc<__il::Il2CppArray<u8>>,
            pub KeyValue: __il::Gc<__il::Il2CppArray<u8>>,
            pub LegalBlockSizesValue: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Security::Cryptography::KeySizes>>>,
            pub LegalKeySizesValue: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Security::Cryptography::KeySizes>>>,
            pub KeySizeValue: i32,
            pub ModeValue: crate::System::Security::Cryptography::CipherMode,
            pub PaddingValue: crate::System::Security::Cryptography::PaddingMode,
        }
        methods {
            inst fn Clear();
            static fn Create(algName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::Cryptography::SymmetricAlgorithm>;
            virtual(22) fn CreateDecryptor_0() -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateDecryptor";
            abstract(23) fn CreateDecryptor_Il2CppArray_Il2CppArray1(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, rgbIV: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateDecryptor";
            virtual(20) fn CreateEncryptor_0() -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateEncryptor";
            abstract(21) fn CreateEncryptor_Il2CppArray_Il2CppArray1(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, rgbIV: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::ICryptoTransform> = "CreateEncryptor";
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            abstract(25) fn GenerateIV();
            abstract(24) fn GenerateKey();
            ctor fn New();
            inst fn ValidKeySize(bitLength: i32) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_BlockSize() -> i32;
            virtual(8) fn get_FeedbackSize() -> i32;
            virtual(9) fn get_IV() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(11) fn get_Key() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(14) fn get_KeySize() -> i32;
            virtual(13) fn get_LegalKeySizes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Security::Cryptography::KeySizes>>>;
            virtual(16) fn get_Mode() -> crate::System::Security::Cryptography::CipherMode;
            virtual(18) fn get_Padding() -> crate::System::Security::Cryptography::PaddingMode;
            virtual(7) fn set_BlockSize(value: i32);
            virtual(10) fn set_IV(value: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(12) fn set_Key(value: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(15) fn set_KeySize(value: i32);
            virtual(17) fn set_Mode(value: crate::System::Security::Cryptography::CipherMode);
            virtual(19) fn set_Padding(value: crate::System::Security::Cryptography::PaddingMode);
        }
    }
}
