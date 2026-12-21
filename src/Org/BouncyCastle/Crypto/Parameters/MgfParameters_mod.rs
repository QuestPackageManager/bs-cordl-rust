use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+MgfParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "MgfParameters", feature = "Org+BouncyCastle+Crypto+Parameters+MgfParameters")]
    class MgfParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationParameters,
        }
        fields {
            pub seed: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetSeed() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray0(seed: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_i32_1(seed: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            inst fn _ctor_Il2CppArray0(seed: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_i32_1(seed: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = ".ctor";
        }
    }
}
