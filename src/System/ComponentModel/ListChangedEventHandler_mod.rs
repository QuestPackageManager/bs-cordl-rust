use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ListChangedEventHandler")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ListChangedEventHandler", feature = "System+ComponentModel+ListChangedEventHandler")]
    class ListChangedEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::ListChangedEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
