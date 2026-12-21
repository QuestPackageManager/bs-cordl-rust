use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+SimpleBlockResult")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "SimpleBlockResult", feature = "Org+BouncyCastle+Crypto+SimpleBlockResult")]
    class SimpleBlockResult: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockResult,
        }
        fields {
            pub result: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Collect_0() -> __il::Gc<__il::Il2CppArray<u8>> = "Collect";
            inst fn Collect_Il2CppArray_i32_1(destination: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "Collect";
            ctor fn New(result: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(result: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Length() -> i32;
        }
    }
}
