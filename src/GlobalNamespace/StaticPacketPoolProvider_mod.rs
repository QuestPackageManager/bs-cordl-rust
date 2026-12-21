use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StaticPacketPoolProvider")]
cordl_type! {
    #[il2cpp("", "StaticPacketPoolProvider", feature = "StaticPacketPoolProvider")]
    class StaticPacketPoolProvider: __il::Il2CppObject {
        methods {
            static fn GetPacketPool<T>() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<T>>;
            static fn TryGetPacketPool(t: __il::Gc<crate::System::Type>, pool: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::IPacketPool>>) -> bool;
        }
    }
}
