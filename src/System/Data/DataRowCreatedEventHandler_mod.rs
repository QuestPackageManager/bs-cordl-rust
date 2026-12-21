use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRowCreatedEventHandler")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowCreatedEventHandler", feature = "System+Data+DataRowCreatedEventHandler")]
    class DataRowCreatedEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, r: __il::Gc<crate::System::Data::DataRow>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
