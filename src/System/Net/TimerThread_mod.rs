use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+TimerThread")]
cordl_type! {
    #[il2cpp("System.Net", "TimerThread", feature = "System+Net+TimerThread")]
    class TimerThread: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Net+TimerThread+Callback")]
            pub Callback = crate::System::Net::TimerThread_Callback;
            #[cfg(feature = "System+Net+TimerThread+InfiniteTimer")]
            pub InfiniteTimer = crate::System::Net::TimerThread_InfiniteTimer;
            #[cfg(feature = "System+Net+TimerThread+InfiniteTimerQueue")]
            pub InfiniteTimerQueue = crate::System::Net::TimerThread_InfiniteTimerQueue;
            #[cfg(feature = "System+Net+TimerThread+Queue")]
            pub Queue = crate::System::Net::TimerThread_Queue;
            #[cfg(feature = "System+Net+TimerThread+Timer")]
            pub Timer = crate::System::Net::TimerThread_Timer;
            #[cfg(feature = "System+Net+TimerThread+TimerNode")]
            pub TimerNode = crate::System::Net::TimerThread_TimerNode;
            #[cfg(feature = "System+Net+TimerThread+TimerQueue")]
            pub TimerQueue = crate::System::Net::TimerThread_TimerQueue;
        }
        methods {
            static fn CreateQueue(durationMilliseconds: i32) -> __il::Gc<crate::System::Net::TimerThread_Queue>;
            static fn GetOrCreateQueue(durationMilliseconds: i32) -> __il::Gc<crate::System::Net::TimerThread_Queue>;
            static fn IsTickBetween(start: i32, end: i32, comparand: i32) -> bool;
            static fn OnDomainUnload(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::EventArgs>);
            static fn Prod();
            static fn StopTimerThread();
            static fn ThreadProc();
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+TimerThread+Callback")]
cordl_type! {
    #[il2cpp("System.Net", "TimerThread/Callback", feature = "System+Net+TimerThread+Callback")]
    class TimerThread_Callback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(timer: __il::Gc<crate::System::Net::TimerThread_Timer>, timeNoticed: i32, context: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+TimerThread+InfiniteTimer")]
cordl_type! {
    #[il2cpp("System.Net", "TimerThread/InfiniteTimer", feature = "System+Net+TimerThread+InfiniteTimer")]
    class TimerThread_InfiniteTimer: crate::System::Net::TimerThread_Timer {
        fields {
            pub cancelled: i32,
        }
        methods {
            virtual(5) fn Cancel() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_HasExpired() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+TimerThread+InfiniteTimerQueue")]
cordl_type! {
    #[il2cpp("System.Net", "TimerThread/InfiniteTimerQueue", feature = "System+Net+TimerThread+InfiniteTimerQueue")]
    class TimerThread_InfiniteTimerQueue: crate::System::Net::TimerThread_Queue {
        methods {
            virtual(4) fn CreateTimer(callback: __il::Gc<crate::System::Net::TimerThread_Callback>, context: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Net::TimerThread_Timer>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+TimerThread+Queue")]
cordl_type! {
    #[il2cpp("System.Net", "TimerThread/Queue", feature = "System+Net+TimerThread+Queue")]
    class TimerThread_Queue: __il::Il2CppObject, contract = TimerThread_Queue_Methods {
        fields {
            pub m_DurationMilliseconds: i32,
        }
        methods {
            abstract(4) fn CreateTimer(callback: __il::Gc<crate::System::Net::TimerThread_Callback>, context: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Net::TimerThread_Timer>;
            ctor fn New(durationMilliseconds: i32);
            inst fn _ctor(durationMilliseconds: i32) = ".ctor";
            inst fn get_Duration() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+TimerThread+Timer")]
cordl_type! {
    #[il2cpp("System.Net", "TimerThread/Timer", feature = "System+Net+TimerThread+Timer")]
    class TimerThread_Timer: __il::Il2CppObject, contract = TimerThread_Timer_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_StartTimeMilliseconds: i32,
            pub m_DurationMilliseconds: i32,
        }
        methods {
            abstract(5) fn Cancel() -> bool;
            inst fn Dispose();
            ctor fn New(durationMilliseconds: i32);
            inst fn _ctor(durationMilliseconds: i32) = ".ctor";
            inst fn get_Expiration() -> i32;
            abstract(6) fn get_HasExpired() -> bool;
            inst fn get_StartTime() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+TimerThread+TimerNode")]
cordl_type! {
    #[il2cpp("System.Net", "TimerThread/TimerNode", feature = "System+Net+TimerThread+TimerNode")]
    class TimerThread_TimerNode: crate::System::Net::TimerThread_Timer {
        fields {
            pub m_TimerState: crate::System::Net::TimerThread_TimerNode_TimerState,
            pub m_Callback: __il::Gc<crate::System::Net::TimerThread_Callback>,
            pub m_Context: __il::Gc<__il::Il2CppObject>,
            pub m_QueueLock: __il::Gc<__il::Il2CppObject>,
            pub next: __il::Gc<crate::System::Net::TimerThread_TimerNode>,
            pub prev: __il::Gc<crate::System::Net::TimerThread_TimerNode>,
        }
        types {
            #[cfg(feature = "System+Net+TimerThread+TimerNode+TimerState")]
            pub TimerState = crate::System::Net::TimerThread_TimerNode_TimerState;
        }
        methods {
            virtual(5) fn Cancel() -> bool;
            inst fn Fire() -> bool;
            ctor fn New_1();
            ctor fn New_TimerThread_Callback_Il2CppObject_i32_Il2CppObject0(callback: __il::Gc<crate::System::Net::TimerThread_Callback>, context: __il::Gc<__il::Il2CppObject>, durationMilliseconds: i32, queueLock: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_TimerThread_Callback_Il2CppObject_i32_Il2CppObject0(callback: __il::Gc<crate::System::Net::TimerThread_Callback>, context: __il::Gc<__il::Il2CppObject>, durationMilliseconds: i32, queueLock: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(6) fn get_HasExpired() -> bool;
            inst fn get_Next() -> __il::Gc<crate::System::Net::TimerThread_TimerNode>;
            inst fn get_Prev() -> __il::Gc<crate::System::Net::TimerThread_TimerNode>;
            inst fn set_Next(value: __il::Gc<crate::System::Net::TimerThread_TimerNode>);
            inst fn set_Prev(value: __il::Gc<crate::System::Net::TimerThread_TimerNode>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+TimerThread+TimerNode+TimerState")]
cordl_type! {
    #[il2cpp("System.Net", "TimerThread/TimerNode/TimerState")]
    enum TimerThread_TimerNode_TimerState: i32 {
        Cancelled = 2i32,
        Fired = 1i32,
        Ready = 0i32,
        Sentinel = 3i32,
    }
}
#[cfg(feature = "cordl_class_System+Net+TimerThread+TimerQueue")]
cordl_type! {
    #[il2cpp("System.Net", "TimerThread/TimerQueue", feature = "System+Net+TimerThread+TimerQueue")]
    class TimerThread_TimerQueue: crate::System::Net::TimerThread_Queue {
        fields {
            pub m_ThisHandle: crate::System::IntPtr,
            pub m_Timers: __il::Gc<crate::System::Net::TimerThread_TimerNode>,
        }
        methods {
            virtual(4) fn CreateTimer(callback: __il::Gc<crate::System::Net::TimerThread_Callback>, context: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Net::TimerThread_Timer>;
            inst fn Fire(nextExpiration: __il::ByRefMut<i32>) -> bool;
            ctor fn New(durationMilliseconds: i32);
            inst fn _ctor(durationMilliseconds: i32) = ".ctor";
        }
    }
}
