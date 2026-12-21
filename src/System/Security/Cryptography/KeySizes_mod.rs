use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+KeySizes")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "KeySizes", feature = "System+Security+Cryptography+KeySizes")]
    class KeySizes: __il::Il2CppObject {
        fields {
            pub m_minSize: i32,
            pub m_maxSize: i32,
            pub m_skipSize: i32,
        }
        methods {
            inst fn IsLegal(keySize: i32) -> bool;
            static fn IsLegalKeySize(legalKeys: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Security::Cryptography::KeySizes>>>, _cordl_size: i32) -> bool;
            ctor fn New(minSize: i32, maxSize: i32, skipSize: i32);
            inst fn _ctor(minSize: i32, maxSize: i32, skipSize: i32) = ".ctor";
            inst fn get_MaxSize() -> i32;
            inst fn get_MinSize() -> i32;
            inst fn get_SkipSize() -> i32;
        }
    }
}
