use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ThreadStaticPacketPool_1")]
cordl_type! {
    #[il2cpp("", "ThreadStaticPacketPool`1", feature = "ThreadStaticPacketPool_1")]
    class ThreadStaticPacketPool_1<T>: __il::Il2CppObject {
        methods {
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<T>>;
        }
    }
}
