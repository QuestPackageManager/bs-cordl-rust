use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataTableClearEventArgs")]
cordl_type! {
    #[il2cpp("System.Data", "DataTableClearEventArgs", feature = "System+Data+DataTableClearEventArgs")]
    class DataTableClearEventArgs: crate::System::EventArgs {
        fields {
            pub _Table_k__BackingField: __il::Gc<crate::System::Data::DataTable>,
        }
        methods {
            ctor fn New(dataTable: __il::Gc<crate::System::Data::DataTable>);
            inst fn _ctor(dataTable: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
        }
    }
}
