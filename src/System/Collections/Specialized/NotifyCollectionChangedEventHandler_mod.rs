use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+NotifyCollectionChangedEventHandler")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "NotifyCollectionChangedEventHandler", feature = "System+Collections+Specialized+NotifyCollectionChangedEventHandler")]
    class NotifyCollectionChangedEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Collections::Specialized::NotifyCollectionChangedEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
