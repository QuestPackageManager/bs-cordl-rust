use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRowChangeEventHandler")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowChangeEventHandler", feature = "System+Data+DataRowChangeEventHandler")]
    class DataRowChangeEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Data::DataRowChangeEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
