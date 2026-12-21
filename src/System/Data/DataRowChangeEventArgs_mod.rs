use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRowChangeEventArgs")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowChangeEventArgs", feature = "System+Data+DataRowChangeEventArgs")]
    class DataRowChangeEventArgs: crate::System::EventArgs {
        fields {
            pub _Row_k__BackingField: __il::Gc<crate::System::Data::DataRow>,
            pub _Action_k__BackingField: crate::System::Data::DataRowAction,
        }
        methods {
            ctor fn New(row: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction);
            inst fn _ctor(row: __il::Gc<crate::System::Data::DataRow>, action: crate::System::Data::DataRowAction) = ".ctor";
        }
    }
}
