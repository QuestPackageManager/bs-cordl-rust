use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+SafeHandle")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "SafeHandle", feature = "System+Runtime+InteropServices+SafeHandle")]
    class SafeHandle: crate::System::Runtime::ConstrainedExecution::CriticalFinalizerObject, contract = SafeHandle_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub handle: crate::System::IntPtr,
            pub _state: i32,
            pub _ownsHandle: bool,
            pub _fullyInitialized: bool,
        }
        consts {
            RefCount_Mask: i32 = 2147483644i32;
            RefCount_One: i32 = 4i32;
        }
        methods {
            inst fn Close();
            inst fn DangerousAddRef(success: __il::ByRefMut<bool>);
            inst fn DangerousGetHandle() -> crate::System::IntPtr;
            inst fn DangerousRelease();
            inst fn DangerousReleaseInternal(dispose: bool);
            inst fn Dispose_0() = "Dispose";
            virtual(6) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            inst fn InternalDispose();
            inst fn InternalFinalize();
            ctor fn New(invalidHandleValue: crate::System::IntPtr, ownsHandle: bool);
            abstract(7) fn ReleaseHandle() -> bool;
            inst fn SetHandle(handle: crate::System::IntPtr);
            inst fn SetHandleAsInvalid();
            inst fn _ctor(invalidHandleValue: crate::System::IntPtr, ownsHandle: bool) = ".ctor";
            inst fn get_IsClosed() -> bool;
            abstract(5) fn get_IsInvalid() -> bool;
        }
    }
}
