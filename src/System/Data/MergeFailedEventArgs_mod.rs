use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+MergeFailedEventArgs")]
cordl_type! {
    #[il2cpp("System.Data", "MergeFailedEventArgs", feature = "System+Data+MergeFailedEventArgs")]
    class MergeFailedEventArgs: crate::System::EventArgs {
        fields {
            pub _Table_k__BackingField: __il::Gc<crate::System::Data::DataTable>,
            pub _Conflict_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>, conflict: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>, conflict: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Conflict() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
