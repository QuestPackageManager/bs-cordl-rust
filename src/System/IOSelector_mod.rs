use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IOSelector")]
cordl_type! {
    #[il2cpp("System", "IOSelector", feature = "System+IOSelector")]
    class IOSelector: __il::Il2CppObject {
        methods {
            static fn Add(handle: crate::System::IntPtr, job: __il::Gc<crate::System::IOSelectorJob>);
        }
    }
}
