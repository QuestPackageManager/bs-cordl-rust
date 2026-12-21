use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ThreadPoolWorkQueueThreadLocals")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadPoolWorkQueueThreadLocals", feature = "System+Threading+ThreadPoolWorkQueueThreadLocals")]
    class ThreadPoolWorkQueueThreadLocals: __il::Il2CppObject {
        fields {
            pub workQueue: __il::Gc<crate::System::Threading::ThreadPoolWorkQueue>,
            pub workStealingQueue: __il::Gc<crate::System::Threading::ThreadPoolWorkQueue_WorkStealingQueue>,
            pub random: __il::Gc<crate::System::Random>,
        }
        methods {
            inst fn CleanUp();
            virtual(1) fn Finalize();
            ctor fn New(tpq: __il::Gc<crate::System::Threading::ThreadPoolWorkQueue>);
            inst fn _ctor(tpq: __il::Gc<crate::System::Threading::ThreadPoolWorkQueue>) = ".ctor";
        }
    }
}
