use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+KeyedHashAlgorithm")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "KeyedHashAlgorithm", feature = "System+Security+Cryptography+KeyedHashAlgorithm")]
    class KeyedHashAlgorithm: crate::System::Security::Cryptography::HashAlgorithm, contract = KeyedHashAlgorithm_Methods {
        fields {
            pub KeyValue: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(12) fn Dispose(disposing: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(19) fn get_Key() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(20) fn set_Key(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
