use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RSAParameters")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RSAParameters", feature = "System+Security+Cryptography+RSAParameters")]
    struct RSAParameters {
        fields {
            pub Exponent: __il::Gc<__il::Il2CppArray<u8>>,
            pub Modulus: __il::Gc<__il::Il2CppArray<u8>>,
            pub P: __il::Gc<__il::Il2CppArray<u8>>,
            pub Q: __il::Gc<__il::Il2CppArray<u8>>,
            pub DP: __il::Gc<__il::Il2CppArray<u8>>,
            pub DQ: __il::Gc<__il::Il2CppArray<u8>>,
            pub InverseQ: __il::Gc<__il::Il2CppArray<u8>>,
            pub D: __il::Gc<__il::Il2CppArray<u8>>,
        }
    }
}
