use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRowBuilder")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowBuilder", feature = "System+Data+DataRowBuilder")]
    class DataRowBuilder: __il::Il2CppObject {
        fields {
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _record: i32,
        }
        methods {
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>, record: i32);
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>, record: i32) = ".ctor";
        }
    }
}
