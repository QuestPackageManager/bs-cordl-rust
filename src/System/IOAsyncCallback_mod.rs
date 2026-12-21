use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IOAsyncCallback")]
cordl_type! {
    #[il2cpp("System", "IOAsyncCallback", feature = "System+IOAsyncCallback")]
    class IOAsyncCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ioares: __il::Gc<crate::System::IOAsyncResult>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
