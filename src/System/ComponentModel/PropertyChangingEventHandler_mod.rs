use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+PropertyChangingEventHandler")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "PropertyChangingEventHandler", feature = "System+ComponentModel+PropertyChangingEventHandler")]
    class PropertyChangingEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::ComponentModel::PropertyChangingEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
