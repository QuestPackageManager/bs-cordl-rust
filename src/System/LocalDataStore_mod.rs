use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+LocalDataStore")]
cordl_type! {
    #[il2cpp("System", "LocalDataStore", feature = "System+LocalDataStore")]
    class LocalDataStore: __il::Il2CppObject {
        fields {
            pub m_DataTable: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::LocalDataStoreElement>>>,
            pub m_Manager: __il::Gc<crate::System::LocalDataStoreMgr>,
        }
        methods {
            inst fn Dispose();
            inst fn FreeData(slot: i32, cookie: i64);
            inst fn GetData(slot: __il::Gc<crate::System::LocalDataStoreSlot>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(mgr: __il::Gc<crate::System::LocalDataStoreMgr>, InitialCapacity: i32);
            inst fn PopulateElement(slot: __il::Gc<crate::System::LocalDataStoreSlot>) -> __il::Gc<crate::System::LocalDataStoreElement>;
            inst fn SetData(slot: __il::Gc<crate::System::LocalDataStoreSlot>, data: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(mgr: __il::Gc<crate::System::LocalDataStoreMgr>, InitialCapacity: i32) = ".ctor";
        }
    }
}
