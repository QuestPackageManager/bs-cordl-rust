use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Check")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "Check", feature = "Org+BouncyCastle+Crypto+Check")]
    class Check: __il::Il2CppObject {
        methods {
            static fn DataLength_Il2CppArray_i32_i32_Il2CppString1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, msg: __il::Gc<__il::Il2CppString>) = "DataLength";
            static fn DataLength__cordl_bool_Il2CppString0(condition: bool, msg: __il::Gc<__il::Il2CppString>) = "DataLength";
            ctor fn New();
            static fn OutputLength(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, msg: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
