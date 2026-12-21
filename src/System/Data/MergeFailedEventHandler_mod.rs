use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+MergeFailedEventHandler")]
cordl_type! {
    #[il2cpp("System.Data", "MergeFailedEventHandler", feature = "System+Data+MergeFailedEventHandler")]
    class MergeFailedEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Data::MergeFailedEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
