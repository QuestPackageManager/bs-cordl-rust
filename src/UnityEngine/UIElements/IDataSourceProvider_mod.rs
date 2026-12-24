use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IDataSourceProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IDataSourceProvider", feature = "UnityEngine+UIElements+IDataSourceProvider")]
    interface IDataSourceProvider, contract = IDataSourceProvider_Methods {
        methods {
            virtual(0) fn get_dataSource() -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn get_dataSourcePath() -> crate::Unity::Properties::PropertyPath;
        }
    }
}
