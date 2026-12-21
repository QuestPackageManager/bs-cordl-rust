use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+WindowsImpersonationContext")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "WindowsImpersonationContext", feature = "System+Security+Principal+WindowsImpersonationContext")]
    class WindowsImpersonationContext: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _token: crate::System::IntPtr,
            pub undo: bool,
        }
        methods {
            static fn CloseToken(token: crate::System::IntPtr) -> bool;
            inst fn Dispose();
            static fn DuplicateToken(token: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New(token: crate::System::IntPtr);
            static fn RevertToSelf() -> bool;
            static fn SetCurrentToken(token: crate::System::IntPtr) -> bool;
            inst fn Undo();
            inst fn _ctor(token: crate::System::IntPtr) = ".ctor";
        }
    }
}
