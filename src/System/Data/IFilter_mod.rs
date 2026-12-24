use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+IFilter")]
cordl_type! {
    #[il2cpp("System.Data", "IFilter", feature = "System+Data+IFilter")]
    interface IFilter, contract = IFilter_Methods {
        methods {
            virtual(0) fn Invoke(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> bool;
        }
    }
}
