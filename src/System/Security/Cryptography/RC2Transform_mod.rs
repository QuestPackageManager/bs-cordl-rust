use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RC2Transform")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RC2Transform", feature = "System+Security+Cryptography+RC2Transform")]
    class RC2Transform: crate::Mono::Security::Cryptography::SymmetricTransform {
        fields {
            pub R0: u16,
            pub R1: u16,
            pub R2: u16,
            pub R3: u16,
            pub K: __il::Gc<__il::Il2CppArray<u16>>,
            pub j: i32,
        }
        methods {
            virtual(15) fn ECB(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New(rc2Algo: __il::Gc<crate::System::Security::Cryptography::RC2>, encryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(rc2Algo: __il::Gc<crate::System::Security::Cryptography::RC2>, encryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
