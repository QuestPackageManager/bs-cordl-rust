use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+HMACMD5")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "HMACMD5", feature = "System+Security+Cryptography+HMACMD5")]
    class HMACMD5: crate::System::Security::Cryptography::HMAC {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
