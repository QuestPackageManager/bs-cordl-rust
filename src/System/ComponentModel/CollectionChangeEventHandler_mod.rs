use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+CollectionChangeEventHandler")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "CollectionChangeEventHandler", feature = "System+ComponentModel+CollectionChangeEventHandler")]
    class CollectionChangeEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
