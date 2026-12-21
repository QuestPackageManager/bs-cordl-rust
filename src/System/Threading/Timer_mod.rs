use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Timer")]
cordl_type! {
    #[il2cpp("System.Threading", "Timer", feature = "System+Threading+Timer")]
    class Timer: crate::System::MarshalByRefObject {
        implements {
            crate::System::IAsyncDisposable,
            crate::System::IDisposable,
        }
        fields {
            pub callback: __il::Gc<crate::System::Threading::TimerCallback>,
            pub state: __il::Gc<__il::Il2CppObject>,
            pub due_time_ms: i64,
            pub period_ms: i64,
            pub next_run: i64,
            pub disposed: bool,
            pub is_dead: bool,
            pub is_added: bool,
        }
        types {
            #[cfg(feature = "System+Threading+Timer+Scheduler")]
            pub Scheduler = crate::System::Threading::Timer_Scheduler;
            #[cfg(feature = "System+Threading+Timer+TimerComparer")]
            pub TimerComparer = crate::System::Threading::Timer_TimerComparer;
        }
        methods {
            inst fn Change_TimeSpan_TimeSpan1(dueTime: crate::System::TimeSpan, period: crate::System::TimeSpan) -> bool = "Change";
            inst fn Change_i32_i32_0(dueTime: i32, period: i32) -> bool = "Change";
            inst fn Change_i64_i64__cordl_bool2(dueTime: i64, period: i64, first: bool) -> bool = "Change";
            inst fn Dispose();
            inst fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            static fn GetTimeMonotonic() -> i64;
            inst fn Init(callback: __il::Gc<crate::System::Threading::TimerCallback>, state: __il::Gc<__il::Il2CppObject>, dueTime: i64, period: i64);
            inst fn KeepRootedWhileScheduled();
            ctor fn New_TimeSpan_TimeSpan1(callback: __il::Gc<crate::System::Threading::TimerCallback>, state: __il::Gc<__il::Il2CppObject>, dueTime: crate::System::TimeSpan, period: crate::System::TimeSpan);
            ctor fn New_i32_i32_0(callback: __il::Gc<crate::System::Threading::TimerCallback>, state: __il::Gc<__il::Il2CppObject>, dueTime: i32, period: i32);
            inst fn _ctor_TimeSpan_TimeSpan1(callback: __il::Gc<crate::System::Threading::TimerCallback>, state: __il::Gc<__il::Il2CppObject>, dueTime: crate::System::TimeSpan, period: crate::System::TimeSpan) = ".ctor";
            inst fn _ctor_i32_i32_0(callback: __il::Gc<crate::System::Threading::TimerCallback>, state: __il::Gc<__il::Il2CppObject>, dueTime: i32, period: i32) = ".ctor";
            static fn get_scheduler() -> __il::Gc<crate::System::Threading::Timer_Scheduler>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Timer+Scheduler")]
cordl_type! {
    #[il2cpp("System.Threading", "Timer/Scheduler", feature = "System+Threading+Timer+Scheduler")]
    class Timer_Scheduler: __il::Il2CppObject {
        fields {
            pub needReSort: bool,
            pub list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Threading::Timer>>>,
            pub current_next_run: i64,
            pub changed: __il::Gc<crate::System::Threading::ManualResetEvent>,
        }
        methods {
            inst fn Add(timer: __il::Gc<crate::System::Threading::Timer>);
            inst fn Change(timer: __il::Gc<crate::System::Threading::Timer>, new_next_run: i64);
            inst fn FireTimer(timer: __il::Gc<crate::System::Threading::Timer>);
            inst fn InitScheduler();
            inst fn InternalRemove(timer: __il::Gc<crate::System::Threading::Timer>);
            ctor fn New();
            inst fn Remove(timer: __il::Gc<crate::System::Threading::Timer>);
            inst fn RunSchedulerLoop() -> i32;
            inst fn SchedulerThread();
            static fn TimerCB(o: __il::Gc<__il::Il2CppObject>);
            inst fn WakeupScheduler();
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::System::Threading::Timer_Scheduler>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Timer+TimerComparer")]
cordl_type! {
    #[il2cpp("System.Threading", "Timer/TimerComparer", feature = "System+Threading+Timer+TimerComparer")]
    struct Timer_TimerComparer, default = zeroed {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<crate::System::Threading::Timer>>,
            crate::System::Collections::IComparer,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Compare(tx: __il::Gc<crate::System::Threading::Timer>, ty: __il::Gc<crate::System::Threading::Timer>) -> i32;
            inst fn System_Collections_IComparer_Compare(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IComparer.Compare";
        }
    }
}
