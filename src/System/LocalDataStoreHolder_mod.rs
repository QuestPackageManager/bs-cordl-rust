use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+LocalDataStoreHolder")]
cordl_type! {
    #[il2cpp("System", "LocalDataStoreHolder", feature = "System+LocalDataStoreHolder")]
    class LocalDataStoreHolder: __il::Il2CppObject {
        fields {
            pub m_Store: __il::Gc<crate::System::LocalDataStore>,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New(store: __il::Gc<crate::System::LocalDataStore>);
            inst fn _ctor(store: __il::Gc<crate::System::LocalDataStore>) = ".ctor";
            inst fn get_Store() -> __il::Gc<crate::System::LocalDataStore>;
        }
    }
}
