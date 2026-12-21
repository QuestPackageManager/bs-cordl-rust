use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+LocalDataStoreMgr")]
cordl_type! {
    #[il2cpp("System", "LocalDataStoreMgr", feature = "System+LocalDataStoreMgr")]
    class LocalDataStoreMgr: __il::Il2CppObject {
        fields {
            pub m_SlotInfoTable: __il::Gc<__il::Il2CppArray<bool>>,
            pub m_FirstAvailableSlot: i32,
            pub m_ManagedLocalDataStores: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::LocalDataStore>>>,
            pub m_KeyToSlotMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::LocalDataStoreSlot>>>,
            pub m_CookieGenerator: i64,
        }
        methods {
            inst fn AllocateDataSlot() -> __il::Gc<crate::System::LocalDataStoreSlot>;
            inst fn AllocateNamedDataSlot(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::LocalDataStoreSlot>;
            inst fn CreateLocalDataStore() -> __il::Gc<crate::System::LocalDataStoreHolder>;
            inst fn DeleteLocalDataStore(store: __il::Gc<crate::System::LocalDataStore>);
            inst fn FreeDataSlot(slot: i32, cookie: i64);
            inst fn FreeNamedDataSlot(name: __il::Gc<__il::Il2CppString>);
            inst fn GetNamedDataSlot(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::LocalDataStoreSlot>;
            inst fn GetSlotTableLength() -> i32;
            ctor fn New();
            inst fn ValidateSlot(slot: __il::Gc<crate::System::LocalDataStoreSlot>);
            inst fn _ctor() = ".ctor";
        }
    }
}
