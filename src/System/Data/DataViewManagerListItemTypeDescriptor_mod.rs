use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataViewManagerListItemTypeDescriptor")]
cordl_type! {
    #[il2cpp("System.Data", "DataViewManagerListItemTypeDescriptor", feature = "System+Data+DataViewManagerListItemTypeDescriptor")]
    class DataViewManagerListItemTypeDescriptor: __il::Il2CppObject {
        fields {
            pub _dataViewManager: __il::Gc<crate::System::Data::DataViewManager>,
        }
        methods {
            inst fn GetDataView(table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::Data::DataView>;
        }
    }
}
