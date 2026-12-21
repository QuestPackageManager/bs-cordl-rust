use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+LocalDataStoreSlot")]
cordl_type! {
    #[il2cpp("System", "LocalDataStoreSlot", feature = "System+LocalDataStoreSlot")]
    class LocalDataStoreSlot: __il::Il2CppObject {
        fields {
            pub m_mgr: __il::Gc<crate::System::LocalDataStoreMgr>,
            pub m_slot: i32,
            pub m_cookie: i64,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New(mgr: __il::Gc<crate::System::LocalDataStoreMgr>, slot: i32, cookie: i64);
            inst fn _ctor(mgr: __il::Gc<crate::System::LocalDataStoreMgr>, slot: i32, cookie: i64) = ".ctor";
            inst fn get_Cookie() -> i64;
            inst fn get_Manager() -> __il::Gc<crate::System::LocalDataStoreMgr>;
            inst fn get_Slot() -> i32;
        }
    }
}
