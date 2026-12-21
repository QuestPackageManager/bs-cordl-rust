use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+HMACSHA384")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "HMACSHA384", feature = "System+Security+Cryptography+HMACSHA384")]
    class HMACSHA384: crate::System::Security::Cryptography::HMAC, fields_at = 0x61 {
        fields {
            pub m_useLegacyBlockSize: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_BlockSize() -> i32;
        }
    }
}
