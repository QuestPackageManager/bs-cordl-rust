use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ICertificateEncryptionProvider")]
cordl_type! {
    #[il2cpp("", "ICertificateEncryptionProvider", feature = "ICertificateEncryptionProvider")]
    interface ICertificateEncryptionProvider {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn SignData(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
