use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+AsyncCallback")]
cordl_type! {
    #[il2cpp("System", "AsyncCallback", feature = "System+AsyncCallback")]
    class AsyncCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ar: __il::Gc<crate::System::IAsyncResult>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(ar: __il::Gc<crate::System::IAsyncResult>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
