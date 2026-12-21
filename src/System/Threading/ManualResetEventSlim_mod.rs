use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ManualResetEventSlim")]
cordl_type! {
    #[il2cpp("System.Threading", "ManualResetEventSlim", feature = "System+Threading+ManualResetEventSlim")]
    class ManualResetEventSlim: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_lock: __il::Gc<__il::Il2CppObject>,
            pub m_eventObj: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub m_combinedState: i32,
        }
        methods {
            static fn CancellationTokenCallback(obj: __il::Gc<__il::Il2CppObject>);
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EnsureLockObjectCreated();
            static fn ExtractStatePortion(state: i32, mask: i32) -> i32;
            static fn ExtractStatePortionAndShiftRight(state: i32, mask: i32, rightBitShiftCount: i32) -> i32;
            inst fn Initialize(initialState: bool, spinCount: i32);
            inst fn LazyInitializeEvent() -> bool;
            ctor fn New__cordl_bool0(initialState: bool);
            ctor fn New_i32_1(initialState: bool, spinCount: i32);
            inst fn Reset();
            inst fn Set_0() = "Set";
            inst fn Set__cordl_bool1(duringCancellation: bool) = "Set";
            inst fn ThrowIfDisposed();
            inst fn UpdateStateAtomically(newBits: i32, updateBitsMask: i32);
            inst fn Wait(millisecondsTimeout: i32, cancellationToken: crate::System::Threading::CancellationToken) -> bool;
            inst fn _ctor__cordl_bool0(initialState: bool) = ".ctor";
            inst fn _ctor_i32_1(initialState: bool, spinCount: i32) = ".ctor";
            inst fn get_IsSet() -> bool;
            inst fn get_SpinCount() -> i32;
            inst fn get_WaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle>;
            inst fn get_Waiters() -> i32;
            inst fn set_IsSet(value: bool);
            inst fn set_SpinCount(value: i32);
            inst fn set_Waiters(value: i32);
        }
    }
}
