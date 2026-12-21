use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+FreeCallback")]
cordl_type! {
    #[il2cpp("ENet", "FreeCallback", feature = "ENet+FreeCallback")]
    class FreeCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(memory: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(memory: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
