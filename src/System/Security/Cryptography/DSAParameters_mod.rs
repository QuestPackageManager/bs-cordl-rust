use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+DSAParameters")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DSAParameters", feature = "System+Security+Cryptography+DSAParameters")]
    struct DSAParameters {
        fields {
            pub P: __il::Gc<__il::Il2CppArray<u8>>,
            pub Q: __il::Gc<__il::Il2CppArray<u8>>,
            pub G: __il::Gc<__il::Il2CppArray<u8>>,
            pub Y: __il::Gc<__il::Il2CppArray<u8>>,
            pub J: __il::Gc<__il::Il2CppArray<u8>>,
            pub X: __il::Gc<__il::Il2CppArray<u8>>,
            pub Seed: __il::Gc<__il::Il2CppArray<u8>>,
            pub Counter: i32,
        }
    }
}
