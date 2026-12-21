use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+LocalDataStoreElement")]
cordl_type! {
    #[il2cpp("System", "LocalDataStoreElement", feature = "System+LocalDataStoreElement")]
    class LocalDataStoreElement: __il::Il2CppObject {
        fields {
            pub m_value: __il::Gc<__il::Il2CppObject>,
            pub m_cookie: i64,
        }
        methods {
            ctor fn New(cookie: i64);
            inst fn _ctor(cookie: i64) = ".ctor";
            inst fn get_Cookie() -> i64;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
