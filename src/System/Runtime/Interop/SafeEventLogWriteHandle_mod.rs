use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Interop+SafeEventLogWriteHandle")]
cordl_type! {
    #[il2cpp("System.Runtime.Interop", "SafeEventLogWriteHandle", feature = "System+Runtime+Interop+SafeEventLogWriteHandle")]
    class SafeEventLogWriteHandle: crate::Microsoft::Win32::SafeHandles::SafeHandleZeroOrMinusOneIsInvalid {
        methods {
            static fn DeregisterEventSource(hEventLog: crate::System::IntPtr) -> bool;
            ctor fn New();
            static fn RegisterEventSource(uncServerName: __il::Gc<__il::Il2CppString>, sourceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Interop::SafeEventLogWriteHandle>;
            virtual(7) fn ReleaseHandle() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
