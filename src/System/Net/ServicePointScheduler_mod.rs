use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ServicePointScheduler")]
cordl_type! {
    #[il2cpp("System.Net", "ServicePointScheduler", feature = "System+Net+ServicePointScheduler")]
    class ServicePointScheduler: __il::Il2CppObject {
        fields {
            pub _ServicePoint_k__BackingField: __il::Gc<crate::System::Net::ServicePoint>,
            pub running: i32,
            pub maxIdleTime: i32,
            pub schedulerEvent: __il::Gc<crate::System::Net::ServicePointScheduler_AsyncManualResetEvent>,
            pub defaultGroup: __il::Gc<crate::System::Net::ServicePointScheduler_ConnectionGroup>,
            pub groups: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Net::ServicePointScheduler_ConnectionGroup>>>,
            pub operations: __il::Gc<crate::System::Collections::Generic::LinkedList_1<crate::System::ValueTuple_2<__il::Gc<crate::System::Net::ServicePointScheduler_ConnectionGroup>, __il::Gc<crate::System::Net::WebOperation>>>>,
            pub idleConnections: __il::Gc<crate::System::Collections::Generic::LinkedList_1<crate::System::ValueTuple_3<__il::Gc<crate::System::Net::ServicePointScheduler_ConnectionGroup>, __il::Gc<crate::System::Net::WebConnection>, __il::Gc<crate::System::Threading::Tasks::Task>>>>,
            pub currentConnections: i32,
            pub connectionLimit: i32,
            pub idleSince: crate::System::DateTime,
            pub _cordl_ID: i32,
        }
        types {
            #[cfg(feature = "System+Net+ServicePointScheduler+AsyncManualResetEvent")]
            pub AsyncManualResetEvent = crate::System::Net::ServicePointScheduler_AsyncManualResetEvent;
            #[cfg(feature = "System+Net+ServicePointScheduler+ConnectionGroup")]
            pub ConnectionGroup = crate::System::Net::ServicePointScheduler_ConnectionGroup;
        }
        methods {
            inst fn Cleanup();
            inst fn CloseConnectionGroup(groupName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CloseIdleConnection(group: __il::Gc<crate::System::Net::ServicePointScheduler_ConnectionGroup>, connection: __il::Gc<crate::System::Net::WebConnection>);
            inst fn FinalCleanup();
            inst fn GetConnectionGroup(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::ServicePointScheduler_ConnectionGroup>;
            ctor fn New(servicePoint: __il::Gc<crate::System::Net::ServicePoint>, connectionLimit: i32, maxIdleTime: i32);
            inst fn OnConnectionClosed(connection: __il::Gc<crate::System::Net::WebConnection>);
            inst fn OnConnectionCreated(connection: __il::Gc<crate::System::Net::WebConnection>);
            inst fn OperationCompleted(group: __il::Gc<crate::System::Net::ServicePointScheduler_ConnectionGroup>, operation: __il::Gc<crate::System::Net::WebOperation>) -> bool;
            inst fn RemoveIdleConnection(connection: __il::Gc<crate::System::Net::WebConnection>);
            inst fn RemoveOperation(operation: __il::Gc<crate::System::Net::WebOperation>);
            inst fn Run();
            inst fn RunScheduler() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn RunSchedulerIteration();
            inst fn SchedulerIteration(group: __il::Gc<crate::System::Net::ServicePointScheduler_ConnectionGroup>) -> bool;
            inst fn SendRequest(operation: __il::Gc<crate::System::Net::WebOperation>, groupName: __il::Gc<__il::Il2CppString>);
            static fn WaitAsync(workerTask: __il::Gc<crate::System::Threading::Tasks::Task>, millisecondTimeout: i32) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn _Run_b__31_0() -> __il::Gc<crate::System::Threading::Tasks::Task> = "<Run>b__31_0";
            inst fn _ctor(servicePoint: __il::Gc<crate::System::Net::ServicePoint>, connectionLimit: i32, maxIdleTime: i32) = ".ctor";
            inst fn get_MaxIdleTime() -> i32;
            inst fn get_ServicePoint() -> __il::Gc<crate::System::Net::ServicePoint>;
            inst fn set_ServicePoint(value: __il::Gc<crate::System::Net::ServicePoint>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+ServicePointScheduler+AsyncManualResetEvent")]
cordl_type! {
    #[il2cpp("System.Net", "ServicePointScheduler/AsyncManualResetEvent", feature = "System+Net+ServicePointScheduler+AsyncManualResetEvent")]
    class ServicePointScheduler_AsyncManualResetEvent: __il::Il2CppObject {
        fields {
            pub m_tcs: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>,
        }
        methods {
            ctor fn New(state: bool);
            inst fn Reset();
            inst fn Set();
            inst fn WaitAsync(millisecondTimeout: i32) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn _ctor(state: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+ServicePointScheduler+ConnectionGroup")]
cordl_type! {
    #[il2cpp("System.Net", "ServicePointScheduler/ConnectionGroup", feature = "System+Net+ServicePointScheduler+ConnectionGroup")]
    class ServicePointScheduler_ConnectionGroup: __il::Il2CppObject {
        fields {
            pub _Scheduler_k__BackingField: __il::Gc<crate::System::Net::ServicePointScheduler>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _cordl_ID: i32,
            pub connections: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::System::Net::WebConnection>>>,
            pub queue: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::System::Net::WebOperation>>>,
        }
        methods {
            inst fn Cleanup();
            inst fn Close();
            inst fn CreateOrReuseConnection(operation: __il::Gc<crate::System::Net::WebOperation>, force: bool) -> crate::System::ValueTuple_2<__il::Gc<crate::System::Net::WebConnection>, bool>;
            inst fn EnqueueOperation(operation: __il::Gc<crate::System::Net::WebOperation>);
            inst fn FindIdleConnection(operation: __il::Gc<crate::System::Net::WebOperation>) -> __il::Gc<crate::System::Net::WebConnection>;
            inst fn GetNextOperation() -> __il::Gc<crate::System::Net::WebOperation>;
            inst fn IsEmpty() -> bool;
            ctor fn New(scheduler: __il::Gc<crate::System::Net::ServicePointScheduler>, name: __il::Gc<__il::Il2CppString>);
            inst fn RemoveConnection(connection: __il::Gc<crate::System::Net::WebConnection>);
            inst fn _ctor(scheduler: __il::Gc<crate::System::Net::ServicePointScheduler>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Scheduler() -> __il::Gc<crate::System::Net::ServicePointScheduler>;
        }
    }
}
