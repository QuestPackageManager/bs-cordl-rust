use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+InterceptCallback")]
cordl_type! {
    #[il2cpp("ENet", "InterceptCallback", feature = "ENet+InterceptCallback")]
    class InterceptCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(event: __il::ByRefMut<crate::ENet::Event>, address: __il::ByRefMut<crate::ENet::Address>, receivedData: crate::System::IntPtr, receivedDataLength: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(event: __il::ByRefMut<crate::ENet::Event>, address: __il::ByRefMut<crate::ENet::Address>, result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(event: __il::ByRefMut<crate::ENet::Event>, address: __il::ByRefMut<crate::ENet::Address>, receivedData: crate::System::IntPtr, receivedDataLength: i32) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
