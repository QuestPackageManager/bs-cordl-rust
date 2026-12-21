use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+PacketFreeCallback")]
cordl_type! {
    #[il2cpp("ENet", "PacketFreeCallback", feature = "ENet+PacketFreeCallback")]
    class PacketFreeCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(packet: crate::ENet::Packet, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(packet: crate::ENet::Packet);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
