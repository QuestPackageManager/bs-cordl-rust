use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+Win32+NativeMethods")]
cordl_type! {
    #[il2cpp("Microsoft.Win32", "NativeMethods", feature = "Microsoft+Win32+NativeMethods")]
    class NativeMethods: __il::Il2CppObject {
        methods {
            static fn CloseProcess(handle: crate::System::IntPtr) -> bool;
            static fn DuplicateHandle(hSourceProcessHandle: crate::System::Runtime::InteropServices::HandleRef, hSourceHandle: crate::System::Runtime::InteropServices::HandleRef, hTargetProcess: crate::System::Runtime::InteropServices::HandleRef, targetHandle: __il::ByRefMut<__il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>>, dwDesiredAccess: i32, bInheritHandle: bool, dwOptions: i32) -> bool;
            static fn GetCurrentProcess() -> crate::System::IntPtr;
            static fn GetCurrentProcessId() -> i32;
            static fn GetExitCodeProcess_IntPtr0(processHandle: crate::System::IntPtr, exitCode: __il::ByRefMut<i32>) -> bool = "GetExitCodeProcess";
            static fn GetExitCodeProcess_SafeProcessHandle1(processHandle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>, exitCode: __il::ByRefMut<i32>) -> bool = "GetExitCodeProcess";
            static fn GetProcessTimes_IntPtr0(handle: crate::System::IntPtr, creation: __il::ByRefMut<i64>, _cordl_exit: __il::ByRefMut<i64>, kernel: __il::ByRefMut<i64>, user: __il::ByRefMut<i64>) -> bool = "GetProcessTimes";
            static fn GetProcessTimes_SafeProcessHandle1(handle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>, creation: __il::ByRefMut<i64>, _cordl_exit: __il::ByRefMut<i64>, kernel: __il::ByRefMut<i64>, user: __il::ByRefMut<i64>) -> bool = "GetProcessTimes";
        }
    }
}
