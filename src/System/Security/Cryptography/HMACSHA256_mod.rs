use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+HMACSHA256")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "HMACSHA256", feature = "System+Security+Cryptography+HMACSHA256")]
    class HMACSHA256: crate::System::Security::Cryptography::HMAC {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
