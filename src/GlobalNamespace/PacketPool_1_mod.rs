use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PacketPool_1")]
cordl_type! {
    #[il2cpp("", "PacketPool`1", feature = "PacketPool_1")]
    class PacketPool_1<T>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPacketPool,
            crate::GlobalNamespace::IPacketPool_1<T>,
        }
        fields {
            pub _bag: __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1<T>>,
        }
        consts {
            kMaxPoolSize: i32 = 16i32;
        }
        methods {
            inst fn Clear();
            inst fn Fill();
            inst fn IPacketPool_Release(o: __il::Gc<crate::GlobalNamespace::IPoolablePacket>) = "IPacketPool.Release";
            ctor fn New();
            inst fn Obtain() -> T;
            inst fn Release(t: T);
            inst fn _ctor() = ".ctor";
        }
    }
}
