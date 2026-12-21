use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+Win32+SafeHandles+SafePasswordHandle")]
cordl_type! {
    #[il2cpp("Microsoft.Win32.SafeHandles", "SafePasswordHandle", feature = "Microsoft+Win32+SafeHandles+SafePasswordHandle")]
    class SafePasswordHandle: crate::System::Runtime::InteropServices::SafeHandle {
        methods {
            inst fn CreateHandle(password: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            virtual(6) fn Dispose(disposing: bool);
            inst fn FreeHandle();
            inst fn Mono_DangerousGetString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(password: __il::Gc<__il::Il2CppString>);
            virtual(7) fn ReleaseHandle() -> bool;
            inst fn _ctor(password: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(5) fn get_IsInvalid() -> bool;
        }
    }
}
