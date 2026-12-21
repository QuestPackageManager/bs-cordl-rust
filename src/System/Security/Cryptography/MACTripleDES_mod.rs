use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+MACTripleDES")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "MACTripleDES", feature = "System+Security+Cryptography+MACTripleDES")]
    class MACTripleDES: crate::System::Security::Cryptography::KeyedHashAlgorithm {
        fields {
            pub m_encryptor: __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>,
            pub _cs: __il::Gc<crate::System::Security::Cryptography::CryptoStream>,
            pub _ts: __il::Gc<crate::System::Security::Cryptography::TailStream>,
            pub m_bytesPerBlock: i32,
            pub des: __il::Gc<crate::System::Security::Cryptography::TripleDES>,
        }
        methods {
            virtual(12) fn Dispose(disposing: bool);
            virtual(16) fn HashCore(rgbData: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Initialize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
