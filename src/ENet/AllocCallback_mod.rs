use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+AllocCallback")]
cordl_type! {
    #[il2cpp("ENet", "AllocCallback", feature = "ENet+AllocCallback")]
    class AllocCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(_cordl_size: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(_cordl_size: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
