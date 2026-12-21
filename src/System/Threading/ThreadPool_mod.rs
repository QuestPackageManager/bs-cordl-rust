use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ThreadPool")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadPool", feature = "System+Threading+ThreadPool")]
    class ThreadPool: __il::Il2CppObject {
        methods {
            static fn EnsureVMInitialized();
            static fn InitializeVMTp(enableWorkerTracking: __il::ByRefMut<bool>);
            static fn NotifyWorkItemComplete() -> bool;
            static fn NotifyWorkItemProgress();
            static fn NotifyWorkItemProgressNative();
            static fn NotifyWorkItemQueued();
            static fn QueueUserWorkItemHelper(callBack: __il::Gc<crate::System::Threading::WaitCallback>, state: __il::Gc<__il::Il2CppObject>, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>, compressStack: bool, forceGlobal: bool) -> bool;
            static fn QueueUserWorkItem_Action_1_TState__cordl_bool2<TState>(callBack: __il::Gc<crate::System::Action_1<TState>>, state: TState, preferLocal: bool) -> bool = "QueueUserWorkItem";
            static fn QueueUserWorkItem_WaitCallback1(callBack: __il::Gc<crate::System::Threading::WaitCallback>) -> bool = "QueueUserWorkItem";
            static fn QueueUserWorkItem_WaitCallback_Il2CppObject0(callBack: __il::Gc<crate::System::Threading::WaitCallback>, state: __il::Gc<__il::Il2CppObject>) -> bool = "QueueUserWorkItem";
            static fn RegisterWaitForSingleObject_TimeSpan2(waitObject: __il::Gc<crate::System::Threading::WaitHandle>, callBack: __il::Gc<crate::System::Threading::WaitOrTimerCallback>, state: __il::Gc<__il::Il2CppObject>, timeout: crate::System::TimeSpan, executeOnlyOnce: bool) -> __il::Gc<crate::System::Threading::RegisteredWaitHandle> = "RegisterWaitForSingleObject";
            static fn RegisterWaitForSingleObject_i32_1(waitObject: __il::Gc<crate::System::Threading::WaitHandle>, callBack: __il::Gc<crate::System::Threading::WaitOrTimerCallback>, state: __il::Gc<__il::Il2CppObject>, millisecondsTimeOutInterval: i32, executeOnlyOnce: bool) -> __il::Gc<crate::System::Threading::RegisteredWaitHandle> = "RegisterWaitForSingleObject";
            static fn RegisterWaitForSingleObject_u32_ByRefMut__cordl_bool0(waitObject: __il::Gc<crate::System::Threading::WaitHandle>, callBack: __il::Gc<crate::System::Threading::WaitOrTimerCallback>, state: __il::Gc<__il::Il2CppObject>, millisecondsTimeOutInterval: u32, executeOnlyOnce: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>, compressStack: bool) -> __il::Gc<crate::System::Threading::RegisteredWaitHandle> = "RegisterWaitForSingleObject";
            static fn ReportThreadStatus(isWorking: bool);
            static fn RequestWorkerThread() -> bool;
            static fn TryPopCustomWorkItem(workItem: __il::Gc<crate::System::Threading::IThreadPoolWorkItem>) -> bool;
            static fn UnsafeQueueCustomWorkItem(workItem: __il::Gc<crate::System::Threading::IThreadPoolWorkItem>, forceGlobal: bool);
            static fn UnsafeQueueUserWorkItem_Action_1_TState__cordl_bool1<TState>(callBack: __il::Gc<crate::System::Action_1<TState>>, state: TState, preferLocal: bool) -> bool = "UnsafeQueueUserWorkItem";
            static fn UnsafeQueueUserWorkItem_WaitCallback_Il2CppObject0(callBack: __il::Gc<crate::System::Threading::WaitCallback>, state: __il::Gc<__il::Il2CppObject>) -> bool = "UnsafeQueueUserWorkItem";
            static fn get_IsThreadPoolThread() -> bool;
        }
    }
}
