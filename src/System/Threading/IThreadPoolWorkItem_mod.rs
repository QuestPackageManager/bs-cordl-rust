use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+IThreadPoolWorkItem")]
cordl_type! {
    #[il2cpp("System.Threading", "IThreadPoolWorkItem", feature = "System+Threading+IThreadPoolWorkItem")]
    interface IThreadPoolWorkItem, contract = IThreadPoolWorkItem_Methods {
        methods {
            virtual(0) fn ExecuteWorkItem();
            virtual(1) fn MarkAborted(tae: __il::Gc<crate::System::Threading::ThreadAbortException>);
        }
    }
}
