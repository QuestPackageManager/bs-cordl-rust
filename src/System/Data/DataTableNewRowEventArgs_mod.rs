use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataTableNewRowEventArgs")]
cordl_type! {
    #[il2cpp("System.Data", "DataTableNewRowEventArgs", feature = "System+Data+DataTableNewRowEventArgs")]
    class DataTableNewRowEventArgs: crate::System::EventArgs {
        fields {
            pub _Row_k__BackingField: __il::Gc<crate::System::Data::DataRow>,
        }
        methods {
            ctor fn New(dataRow: __il::Gc<crate::System::Data::DataRow>);
            inst fn _ctor(dataRow: __il::Gc<crate::System::Data::DataRow>) = ".ctor";
        }
    }
}
