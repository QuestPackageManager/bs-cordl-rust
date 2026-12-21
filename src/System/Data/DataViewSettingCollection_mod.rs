use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataViewSettingCollection")]
cordl_type! {
    #[il2cpp("System.Data", "DataViewSettingCollection", feature = "System+Data+DataViewSettingCollection")]
    class DataViewSettingCollection: __il::Il2CppObject {
        fields {
            pub _dataViewManager: __il::Gc<crate::System::Data::DataViewManager>,
            pub _list: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            inst fn Remove(table: __il::Gc<crate::System::Data::DataTable>);
            virtual(4) fn get_Item(table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::Data::DataViewSetting>;
            virtual(5) fn set_Item(table: __il::Gc<crate::System::Data::DataTable>, value: __il::Gc<crate::System::Data::DataViewSetting>);
        }
    }
}
