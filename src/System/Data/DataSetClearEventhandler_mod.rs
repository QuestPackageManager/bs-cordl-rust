use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataSetClearEventhandler")]
cordl_type! {
    #[il2cpp("System.Data", "DataSetClearEventhandler", feature = "System+Data+DataSetClearEventhandler")]
    class DataSetClearEventhandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, table: __il::Gc<crate::System::Data::DataTable>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
