use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Thread")]
cordl_type! {
    #[il2cpp("System.Threading", "Thread", feature = "System+Threading+Thread")]
    class Thread: crate::System::Runtime::ConstrainedExecution::CriticalFinalizerObject {
        fields {
            pub internal_thread: __il::Gc<crate::System::Threading::InternalThread>,
            pub m_ThreadStartArg: __il::Gc<__il::Il2CppObject>,
            pub pending_exception: __il::Gc<__il::Il2CppObject>,
            pub m_Delegate: __il::Gc<crate::System::MulticastDelegate>,
            pub m_ExecutionContext: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub m_ExecutionContextBelongsToOuterScope: bool,
            pub principal: __il::Gc<crate::System::Security::Principal::IPrincipal>,
            pub principal_version: i32,
        }
        methods {
            static fn AsyncLocalSetCurrentCulture(args: crate::System::Threading::AsyncLocalValueChangedArgs_1<__il::Gc<crate::System::Globalization::CultureInfo>>);
            static fn AsyncLocalSetCurrentUICulture(args: crate::System::Threading::AsyncLocalValueChangedArgs_1<__il::Gc<crate::System::Globalization::CultureInfo>>);
            static fn BeginCriticalRegion();
            static fn ClrState(thread: __il::Gc<crate::System::Threading::InternalThread>, clr: crate::System::Threading::ThreadState);
            inst fn ConstructInternalThread();
            static fn EndCriticalRegion();
            virtual(1) fn Finalize();
            inst fn GetCurrentCultureNoAppX() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn GetCurrentThread() -> __il::Gc<crate::System::Threading::Thread>;
            static fn GetCurrentThread_icall(thread: __il::ByRefMut<__il::Gc<crate::System::Threading::Thread>>);
            inst fn GetCurrentUICultureNoAppX() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn GetDomainID() -> i32;
            inst fn GetExecutionContextReader() -> crate::System::Threading::ExecutionContext_Reader;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetMutableExecutionContext() -> __il::Gc<crate::System::Threading::ExecutionContext>;
            inst fn GetPriorityNative() -> i32;
            static fn GetProcessDefaultStackSize(maxStackSize: i32) -> i32;
            static fn GetState(thread: __il::Gc<crate::System::Threading::InternalThread>) -> crate::System::Threading::ThreadState;
            inst fn Join();
            inst fn JoinInternal(millisecondsTimeout: i32) -> bool;
            static fn MemoryBarrier();
            ctor fn New_ParameterizedThreadStart1(start: __il::Gc<crate::System::Threading::ParameterizedThreadStart>);
            ctor fn New_ParameterizedThreadStart_i32_2(start: __il::Gc<crate::System::Threading::ParameterizedThreadStart>, maxStackSize: i32);
            ctor fn New_ThreadStart0(start: __il::Gc<crate::System::Threading::ThreadStart>);
            inst fn SetExecutionContext_ExecutionContext0(value: __il::Gc<crate::System::Threading::ExecutionContext>, belongsToCurrentScope: bool) = "SetExecutionContext";
            inst fn SetExecutionContext_ExecutionContext_Reader1(value: crate::System::Threading::ExecutionContext_Reader, belongsToCurrentScope: bool) = "SetExecutionContext";
            static fn SetName_icall(thread: __il::Gc<crate::System::Threading::InternalThread>, name: __il::Gc<__il::Il2CppObject>, nameLength: i32);
            static fn SetName_internal(thread: __il::Gc<crate::System::Threading::InternalThread>, name: __il::Gc<__il::Il2CppString>);
            inst fn SetPriorityNative(priority: i32);
            inst fn SetStart(start: __il::Gc<crate::System::MulticastDelegate>, maxStackSize: i32);
            inst fn SetStartHelper(start: __il::Gc<crate::System::Delegate>, maxStackSize: i32);
            static fn SetState(thread: __il::Gc<crate::System::Threading::InternalThread>, set: crate::System::Threading::ThreadState);
            static fn Sleep(millisecondsTimeout: i32);
            static fn SleepInternal(millisecondsTimeout: i32);
            static fn SpinWait(iterations: i32);
            static fn SpinWait_nop();
            inst fn StartInternal(principal: __il::Gc<__il::Il2CppObject>, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>);
            inst fn Start_0() = "Start";
            inst fn Start_ByRefMut2(stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) = "Start";
            inst fn Start_Il2CppObject1(parameter: __il::Gc<__il::Il2CppObject>) = "Start";
            static fn SystemMaxStackStize() -> i32;
            inst fn Thread_internal(start: __il::Gc<crate::System::MulticastDelegate>) -> bool;
            inst fn ValidateThreadState() -> crate::System::Threading::ThreadState;
            static fn Yield() -> bool;
            static fn YieldInternal() -> bool;
            inst fn _ctor_ParameterizedThreadStart1(start: __il::Gc<crate::System::Threading::ParameterizedThreadStart>) = ".ctor";
            inst fn _ctor_ParameterizedThreadStart_i32_2(start: __il::Gc<crate::System::Threading::ParameterizedThreadStart>, maxStackSize: i32) = ".ctor";
            inst fn _ctor_ThreadStart0(start: __il::Gc<crate::System::Threading::ThreadStart>) = ".ctor";
            static fn get_CurrentContext() -> __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>;
            inst fn get_CurrentCulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn get_CurrentThread() -> __il::Gc<crate::System::Threading::Thread>;
            static fn get_CurrentThreadId() -> i32;
            inst fn get_CurrentUICulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_ExecutionContextBelongsToCurrentScope() -> bool;
            inst fn get_Internal() -> __il::Gc<crate::System::Threading::InternalThread>;
            inst fn get_IsAlive() -> bool;
            inst fn get_IsThreadPoolThread() -> bool;
            inst fn get_IsThreadPoolThreadInternal() -> bool;
            inst fn get_ManagedThreadId() -> i32;
            inst fn get_Priority() -> crate::System::Threading::ThreadPriority;
            static fn nativeInitCultureAccessors();
            inst fn set_CurrentCulture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_CurrentUICulture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_ExecutionContextBelongsToCurrentScope(value: bool);
            inst fn set_IsBackground(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Priority(value: crate::System::Threading::ThreadPriority);
        }
    }
}
