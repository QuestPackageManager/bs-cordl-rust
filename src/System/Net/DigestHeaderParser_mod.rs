use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+DigestHeaderParser")]
cordl_type! {
    #[il2cpp("System.Net", "DigestHeaderParser", feature = "System+Net+DigestHeaderParser")]
    class DigestHeaderParser: __il::Il2CppObject {
        fields {
            pub header: __il::Gc<__il::Il2CppString>,
            pub length: i32,
            pub pos: i32,
            pub values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn GetKey() -> __il::Gc<__il::Il2CppString>;
            inst fn GetKeywordAndValue(key: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            ctor fn New(header: __il::Gc<__il::Il2CppString>);
            inst fn Parse() -> bool;
            inst fn SkipWhitespace();
            inst fn _ctor(header: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Nonce() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Opaque() -> __il::Gc<__il::Il2CppString>;
            inst fn get_QOP() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Realm() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
