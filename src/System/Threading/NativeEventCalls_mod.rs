use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+NativeEventCalls")]
cordl_type! {
    #[il2cpp("System.Threading", "NativeEventCalls", feature = "System+Threading+NativeEventCalls")]
    class NativeEventCalls: __il::Il2CppObject {
        methods {
            static fn CloseEvent_internal(handle: crate::System::IntPtr);
            static fn CreateEvent_icall(manual: bool, initial: bool, name: __il::Gc<__il::Il2CppObject>, name_length: i32, errorCode: __il::ByRefMut<i32>) -> crate::System::IntPtr;
            static fn CreateEvent_internal(manual: bool, initial: bool, name: __il::Gc<__il::Il2CppString>, errorCode: __il::ByRefMut<i32>) -> crate::System::IntPtr;
            static fn ResetEvent(handle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeWaitHandle>) -> bool;
            static fn ResetEvent_internal(handle: crate::System::IntPtr) -> bool;
            static fn SetEvent(handle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeWaitHandle>) -> bool;
            static fn SetEvent_internal(handle: crate::System::IntPtr) -> bool;
        }
    }
}
