use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+WaitHandle")]
cordl_type! {
    #[il2cpp("System.Threading", "WaitHandle", feature = "System+Threading+WaitHandle")]
    class WaitHandle: crate::System::MarshalByRefObject, contract = WaitHandle_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub waitHandle: crate::System::IntPtr,
            pub safeWaitHandle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeWaitHandle>,
            pub hasThreadAffinity: bool,
        }
        consts {
            ERROR_NOT_OWNED_BY_CALLER: i32 = 299i32;
            ERROR_TOO_MANY_POSTS: i32 = 298i32;
            MAX_WAITHANDLES: i32 = 64i32;
            MaxWaitHandles: i32 = 64i32;
            WAIT_ABANDONED: i32 = 128i32;
            WAIT_FAILED: i32 = 2147483647i32;
            WAIT_OBJECT_0: i32 = 0i32;
            WaitTimeout: i32 = 258i32;
        }
        methods {
            virtual(13) fn Close();
            inst fn Dispose_1() = "Dispose";
            virtual(14) fn Dispose__cordl_bool0(explicitDisposing: bool) = "Dispose";
            inst fn Init();
            static fn InternalWaitOne(waitableSafeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, millisecondsTimeout: i64, hasThreadAffinity: bool, exitContext: bool) -> bool;
            ctor fn New();
            inst fn SetHandleInternal(handle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeWaitHandle>);
            static fn ThrowAbandonedMutexException_0() = "ThrowAbandonedMutexException";
            static fn ThrowAbandonedMutexException_i32_WaitHandle1(location: i32, handle: __il::Gc<crate::System::Threading::WaitHandle>) = "ThrowAbandonedMutexException";
            static fn WaitAny_TimeSpan1(waitHandles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::WaitHandle>>>, timeout: crate::System::TimeSpan, exitContext: bool) -> i32 = "WaitAny";
            static fn WaitAny_i32_0(waitHandles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::WaitHandle>>>, millisecondsTimeout: i32, exitContext: bool) -> i32 = "WaitAny";
            static fn WaitMultiple(waitHandles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Threading::WaitHandle>>>, millisecondsTimeout: i32, exitContext: bool, WaitAll: bool) -> i32;
            static fn WaitOneNative(waitableSafeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, millisecondsTimeout: u32, hasThreadAffinity: bool, exitContext: bool) -> i32;
            virtual(10) fn WaitOne_2() -> bool = "WaitOne";
            virtual(12) fn WaitOne_TimeSpan4(timeout: crate::System::TimeSpan) -> bool = "WaitOne";
            virtual(9) fn WaitOne_TimeSpan__cordl_bool1(timeout: crate::System::TimeSpan, exitContext: bool) -> bool = "WaitOne";
            virtual(11) fn WaitOne_i32_3(millisecondsTimeout: i32) -> bool = "WaitOne";
            virtual(8) fn WaitOne_i32__cordl_bool0(millisecondsTimeout: i32, exitContext: bool) -> bool = "WaitOne";
            inst fn WaitOne_i64__cordl_bool5(timeout: i64, exitContext: bool) -> bool = "WaitOne";
            static fn Wait_internal(handles: __il::Gc<__il::Il2CppObject>, numHandles: i32, waitAll: bool, ms: i32) -> i32;
            inst fn _ctor() = ".ctor";
            inst fn get_SafeWaitHandle() -> __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeWaitHandle>;
            virtual(7) fn set_Handle(value: crate::System::IntPtr);
        }
    }
}
