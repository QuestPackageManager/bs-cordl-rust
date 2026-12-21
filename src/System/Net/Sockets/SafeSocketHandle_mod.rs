use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SafeSocketHandle")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SafeSocketHandle", feature = "System+Net+Sockets+SafeSocketHandle")]
    class SafeSocketHandle: crate::Microsoft::Win32::SafeHandles::SafeHandleMinusOneIsInvalid {
        fields {
            pub blocking_threads: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Threading::Thread>>>,
            pub threads_stacktraces: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Threading::Thread>, __il::Gc<crate::System::Diagnostics::StackTrace>>>,
            pub in_cleanup: bool,
        }
        consts {
            ABORT_RETRIES: i32 = 10i32;
            SOCKET_CLOSED: i32 = 10004i32;
        }
        methods {
            ctor fn New_1();
            ctor fn New_IntPtr__cordl_bool0(preexistingHandle: crate::System::IntPtr, ownsHandle: bool);
            inst fn RegisterForBlockingSyscall();
            virtual(7) fn ReleaseHandle() -> bool;
            inst fn UnRegisterForBlockingSyscall();
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_IntPtr__cordl_bool0(preexistingHandle: crate::System::IntPtr, ownsHandle: bool) = ".ctor";
        }
    }
}
