use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+HMAC")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "HMAC", feature = "System+Security+Cryptography+HMAC")]
    class HMAC: crate::System::Security::Cryptography::KeyedHashAlgorithm, contract = HMAC_Methods {
        fields {
            pub blockSizeValue: i32,
            pub m_hashName: __il::Gc<__il::Il2CppString>,
            pub m_hash1: __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>,
            pub m_hash2: __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>,
            pub m_inner: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_outer: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_hashing: bool,
        }
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::HMAC>;
            virtual(12) fn Dispose(disposing: bool);
            virtual(16) fn HashCore(rgb: __il::Gc<__il::Il2CppArray<u8>>, ib: i32, cb: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Initialize();
            inst fn InitializeKey(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            inst fn UpdateIOPadBuffers();
            inst fn _ctor() = ".ctor";
            inst fn get_BlockSizeValue() -> i32;
            virtual(19) fn get_Key() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn set_BlockSizeValue(value: i32);
            virtual(20) fn set_Key(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
