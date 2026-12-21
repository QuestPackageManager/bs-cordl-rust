use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataViewSetting")]
cordl_type! {
    #[il2cpp("System.Data", "DataViewSetting", feature = "System+Data+DataViewSetting")]
    class DataViewSetting: __il::Il2CppObject {
        fields {
            pub _dataViewManager: __il::Gc<crate::System::Data::DataViewManager>,
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _sort: __il::Gc<__il::Il2CppString>,
            pub _rowFilter: __il::Gc<__il::Il2CppString>,
            pub _rowStateFilter: crate::System::Data::DataViewRowState,
            pub _applyDefaultSort: bool,
        }
        methods {
            ctor fn New();
            inst fn SetDataTable(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn SetDataViewManager(dataViewManager: __il::Gc<crate::System::Data::DataViewManager>);
            inst fn _ctor() = ".ctor";
            inst fn get_ApplyDefaultSort() -> bool;
            inst fn get_RowFilter() -> __il::Gc<__il::Il2CppString>;
            inst fn get_RowStateFilter() -> crate::System::Data::DataViewRowState;
            inst fn get_Sort() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
