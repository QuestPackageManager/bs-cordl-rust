use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+DES")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DES", feature = "System+Security+Cryptography+DES")]
    class DES: crate::System::Security::Cryptography::SymmetricAlgorithm, contract = DES_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::DES>;
            static fn IsLegalKeySize(rgbKey: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn IsSemiWeakKey(rgbKey: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn IsWeakKey(rgbKey: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            ctor fn New();
            static fn QuadWordFromBigEndian(block: __il::Gc<__il::Il2CppArray<u8>>) -> u64;
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_Key() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn set_Key(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
