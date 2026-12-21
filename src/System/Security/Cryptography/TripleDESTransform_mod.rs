use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+TripleDESTransform")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "TripleDESTransform", feature = "System+Security+Cryptography+TripleDESTransform")]
    class TripleDESTransform: crate::Mono::Security::Cryptography::SymmetricTransform {
        fields {
            pub E1: __il::Gc<crate::System::Security::Cryptography::DESTransform>,
            pub D2: __il::Gc<crate::System::Security::Cryptography::DESTransform>,
            pub E3: __il::Gc<crate::System::Security::Cryptography::DESTransform>,
            pub D1: __il::Gc<crate::System::Security::Cryptography::DESTransform>,
            pub E2: __il::Gc<crate::System::Security::Cryptography::DESTransform>,
            pub D3: __il::Gc<crate::System::Security::Cryptography::DESTransform>,
        }
        methods {
            virtual(15) fn ECB(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            static fn GetStrongKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(algo: __il::Gc<crate::System::Security::Cryptography::TripleDES>, encryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(algo: __il::Gc<crate::System::Security::Cryptography::TripleDES>, encryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
