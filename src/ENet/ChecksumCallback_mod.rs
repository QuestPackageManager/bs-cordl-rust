use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+ChecksumCallback")]
cordl_type! {
    #[il2cpp("ENet", "ChecksumCallback", feature = "ENet+ChecksumCallback")]
    class ChecksumCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(buffers: crate::System::IntPtr, bufferCount: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u64;
            virtual(13) fn Invoke(buffers: crate::System::IntPtr, bufferCount: i32) -> u64;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
