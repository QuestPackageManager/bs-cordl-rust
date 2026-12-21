use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataTableClearEventHandler")]
cordl_type! {
    #[il2cpp("System.Data", "DataTableClearEventHandler", feature = "System+Data+DataTableClearEventHandler")]
    class DataTableClearEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Data::DataTableClearEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
