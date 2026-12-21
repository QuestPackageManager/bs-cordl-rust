use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataViewManager")]
cordl_type! {
    #[il2cpp("System.Data", "DataViewManager", feature = "System+Data+DataViewManager")]
    class DataViewManager: crate::System::ComponentModel::MarshalByValueComponent {
        fields {
            pub _dataViewSettingsCollection: __il::Gc<crate::System::Data::DataViewSettingCollection>,
            pub _nViews: i32,
        }
        methods {
            inst fn get_DataViewSettings() -> __il::Gc<crate::System::Data::DataViewSettingCollection>;
        }
    }
}
