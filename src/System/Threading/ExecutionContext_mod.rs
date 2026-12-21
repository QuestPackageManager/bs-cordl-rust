use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ExecutionContext")]
cordl_type! {
    #[il2cpp("System.Threading", "ExecutionContext", feature = "System+Threading+ExecutionContext")]
    class ExecutionContext: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _syncContext: __il::Gc<crate::System::Threading::SynchronizationContext>,
            pub _syncContextNoFlow: __il::Gc<crate::System::Threading::SynchronizationContext>,
            pub _logicalCallContext: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>,
            pub _illogicalCallContext: __il::Gc<crate::System::Runtime::Remoting::Messaging::IllogicalCallContext>,
            pub _flags: crate::System::Threading::ExecutionContext_Flags,
            pub _localValues: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Threading::IAsyncLocal>, __il::Gc<__il::Il2CppObject>>>,
            pub _localChangeNotifications: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Threading::IAsyncLocal>>>,
        }
        types {
            #[cfg(feature = "System+Threading+ExecutionContext+CaptureOptions")]
            pub CaptureOptions = crate::System::Threading::ExecutionContext_CaptureOptions;
            #[cfg(feature = "System+Threading+ExecutionContext+Flags")]
            pub Flags = crate::System::Threading::ExecutionContext_Flags;
            #[cfg(feature = "System+Threading+ExecutionContext+Reader")]
            pub Reader = crate::System::Threading::ExecutionContext_Reader;
        }
        methods {
            static fn Capture_0() -> __il::Gc<crate::System::Threading::ExecutionContext> = "Capture";
            static fn Capture_ByRefMut_ExecutionContext_CaptureOptions1(stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>, options: crate::System::Threading::ExecutionContext_CaptureOptions) -> __il::Gc<crate::System::Threading::ExecutionContext> = "Capture";
            inst fn CreateCopy() -> __il::Gc<crate::System::Threading::ExecutionContext>;
            inst fn CreateMutableCopy() -> __il::Gc<crate::System::Threading::ExecutionContext>;
            inst fn Dispose();
            static fn EstablishCopyOnWriteScope_ByRefMut0(ecsw: __il::ByRefMut<crate::System::Threading::ExecutionContextSwitcher>) = "EstablishCopyOnWriteScope";
            static fn EstablishCopyOnWriteScope_Thread__cordl_bool_ByRefMut1(currentThread: __il::Gc<crate::System::Threading::Thread>, knownNullWindowsIdentity: bool, ecsw: __il::ByRefMut<crate::System::Threading::ExecutionContextSwitcher>) = "EstablishCopyOnWriteScope";
            static fn FastCapture() -> __il::Gc<crate::System::Threading::ExecutionContext>;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn IsDefaultFTContext(ignoreSyncCtx: bool) -> bool;
            static fn IsFlowSuppressed() -> bool;
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New__cordl_bool1(isPreAllocatedDefault: bool);
            static fn OnAsyncLocalContextChanged(previous: __il::Gc<crate::System::Threading::ExecutionContext>, current: __il::Gc<crate::System::Threading::ExecutionContext>);
            static fn RunInternal_ContextCallback_1_ByRefMut2<TState>(executionContext: __il::Gc<crate::System::Threading::ExecutionContext>, callback: __il::Gc<crate::System::Threading::ContextCallback_1<TState>>, state: __il::ByRefMut<TState>) = "RunInternal";
            static fn RunInternal_ContextCallback_1_ByRefMut__cordl_bool3<TState>(executionContext: __il::Gc<crate::System::Threading::ExecutionContext>, callback: __il::Gc<crate::System::Threading::ContextCallback_1<TState>>, state: __il::ByRefMut<TState>, preserveSyncCtx: bool) = "RunInternal";
            static fn RunInternal_ContextCallback_Il2CppObject0(executionContext: __il::Gc<crate::System::Threading::ExecutionContext>, callback: __il::Gc<crate::System::Threading::ContextCallback>, state: __il::Gc<__il::Il2CppObject>) = "RunInternal";
            static fn RunInternal_ContextCallback_Il2CppObject__cordl_bool1(executionContext: __il::Gc<crate::System::Threading::ExecutionContext>, callback: __il::Gc<crate::System::Threading::ContextCallback>, state: __il::Gc<__il::Il2CppObject>, preserveSyncCtx: bool) = "RunInternal";
            static fn Run_ExecutionContext_ContextCallback_Il2CppObject0(executionContext: __il::Gc<crate::System::Threading::ExecutionContext>, callback: __il::Gc<crate::System::Threading::ContextCallback>, state: __il::Gc<__il::Il2CppObject>) = "Run";
            static fn Run__cordl_bool1(executionContext: __il::Gc<crate::System::Threading::ExecutionContext>, callback: __il::Gc<crate::System::Threading::ContextCallback>, state: __il::Gc<__il::Il2CppObject>, preserveSyncCtx: bool) = "Run";
            static fn SetExecutionContext(executionContext: __il::Gc<crate::System::Threading::ExecutionContext>, preserveSyncCtx: bool) -> crate::System::Threading::ExecutionContextSwitcher;
            static fn SetLocalValue(local: __il::Gc<crate::System::Threading::IAsyncLocal>, newValue: __il::Gc<__il::Il2CppObject>, needChangeNotifications: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor__cordl_bool1(isPreAllocatedDefault: bool) = ".ctor";
            inst fn get_IllogicalCallContext() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IllogicalCallContext>;
            inst fn get_IsPreAllocatedDefault() -> bool;
            inst fn get_LogicalCallContext() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            inst fn get_SynchronizationContext() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
            inst fn get_SynchronizationContextNoFlow() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
            inst fn get_isFlowSuppressed() -> bool;
            inst fn get_isNewCapture() -> bool;
            inst fn set_IllogicalCallContext(value: __il::Gc<crate::System::Runtime::Remoting::Messaging::IllogicalCallContext>);
            inst fn set_LogicalCallContext(value: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>);
            inst fn set_SynchronizationContext(value: __il::Gc<crate::System::Threading::SynchronizationContext>);
            inst fn set_SynchronizationContextNoFlow(value: __il::Gc<crate::System::Threading::SynchronizationContext>);
            inst fn set_isFlowSuppressed(value: bool);
            inst fn set_isNewCapture(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+ExecutionContext+CaptureOptions")]
cordl_type! {
    #[il2cpp("System.Threading", "ExecutionContext/CaptureOptions")]
    enum ExecutionContext_CaptureOptions: i32 {
        IgnoreSyncCtx = 1i32,
        None = 0i32,
        OptimizeDefaultCase = 2i32,
    }
}
#[cfg(feature = "cordl_class_System+Threading+ExecutionContext+Flags")]
cordl_type! {
    #[il2cpp("System.Threading", "ExecutionContext/Flags")]
    enum ExecutionContext_Flags: i32 {
        IsFlowSuppressed = 2i32,
        IsNewCapture = 1i32,
        IsPreAllocatedDefault = 4i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_System+Threading+ExecutionContext+Reader")]
cordl_type! {
    #[il2cpp("System.Threading", "ExecutionContext/Reader", feature = "System+Threading+ExecutionContext+Reader")]
    struct ExecutionContext_Reader {
        fields {
            pub m_ec: __il::Gc<crate::System::Threading::ExecutionContext>,
        }
        methods {
            inst fn DangerousGetRawExecutionContext() -> __il::Gc<crate::System::Threading::ExecutionContext>;
            inst fn HasSameLocalValues(other: __il::Gc<crate::System::Threading::ExecutionContext>) -> bool;
            inst fn IsDefaultFTContext(ignoreSyncCtx: bool) -> bool;
            inst fn _ctor(ec: __il::Gc<crate::System::Threading::ExecutionContext>) = ".ctor";
            inst fn get_IsFlowSuppressed() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_LogicalCallContext() -> crate::System::Runtime::Remoting::Messaging::LogicalCallContext_Reader;
            inst fn get_SynchronizationContext() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
            inst fn get_SynchronizationContextNoFlow() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
        }
    }
}
