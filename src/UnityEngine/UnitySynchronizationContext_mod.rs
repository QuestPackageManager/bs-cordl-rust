use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UnitySynchronizationContext")]
cordl_type! {
    #[il2cpp("UnityEngine", "UnitySynchronizationContext", feature = "UnityEngine+UnitySynchronizationContext")]
    class UnitySynchronizationContext: crate::System::Threading::SynchronizationContext {
        fields {
            pub m_AsyncWorkQueue: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UnitySynchronizationContext_WorkRequest>>,
            pub m_CurrentFrameWork: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UnitySynchronizationContext_WorkRequest>>,
            pub m_MainThreadID: i32,
            pub m_TrackedCount: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UnitySynchronizationContext+WorkRequest")]
            pub WorkRequest = crate::UnityEngine::UnitySynchronizationContext_WorkRequest;
        }
        methods {
            virtual(9) fn CreateCopy() -> __il::Gc<crate::System::Threading::SynchronizationContext>;
            inst fn Exec();
            static fn ExecutePendingTasks(millisecondsTimeout: i64) -> bool;
            static fn ExecuteTasks();
            inst fn HasPendingTasks() -> bool;
            static fn InitializeSynchronizationContext();
            ctor fn New_List_1_i32_1(queue: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UnitySynchronizationContext_WorkRequest>>, mainThreadID: i32);
            ctor fn New_i32_0(mainThreadID: i32);
            virtual(7) fn OperationCompleted();
            virtual(6) fn OperationStarted();
            virtual(5) fn Post(callback: __il::Gc<crate::System::Threading::SendOrPostCallback>, state: __il::Gc<__il::Il2CppObject>);
            virtual(4) fn Send(callback: __il::Gc<crate::System::Threading::SendOrPostCallback>, state: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_List_1_i32_1(queue: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UnitySynchronizationContext_WorkRequest>>, mainThreadID: i32) = ".ctor";
            inst fn _ctor_i32_0(mainThreadID: i32) = ".ctor";
            inst fn get_MainThreadId() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UnitySynchronizationContext+WorkRequest")]
cordl_type! {
    #[il2cpp("UnityEngine", "UnitySynchronizationContext/WorkRequest", feature = "UnityEngine+UnitySynchronizationContext+WorkRequest")]
    struct UnitySynchronizationContext_WorkRequest {
        fields {
            pub m_DelagateCallback: __il::Gc<crate::System::Threading::SendOrPostCallback>,
            pub m_DelagateState: __il::Gc<__il::Il2CppObject>,
            pub m_WaitHandle: __il::Gc<crate::System::Threading::ManualResetEvent>,
        }
        methods {
            inst fn Invoke();
            inst fn _ctor(callback: __il::Gc<crate::System::Threading::SendOrPostCallback>, state: __il::Gc<__il::Il2CppObject>, waitHandle: __il::Gc<crate::System::Threading::ManualResetEvent>) = ".ctor";
        }
    }
}
