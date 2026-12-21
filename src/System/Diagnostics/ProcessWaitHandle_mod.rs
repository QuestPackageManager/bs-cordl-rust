use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+ProcessWaitHandle")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "ProcessWaitHandle", feature = "System+Diagnostics+ProcessWaitHandle")]
    class ProcessWaitHandle: crate::System::Threading::WaitHandle {
        methods {
            ctor fn New(processHandle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>);
            inst fn _ctor(processHandle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>) = ".ctor";
        }
    }
}
