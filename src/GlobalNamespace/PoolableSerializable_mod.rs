use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PoolableSerializable")]
cordl_type! {
    #[il2cpp("", "PoolableSerializable", feature = "PoolableSerializable")]
    class PoolableSerializable: __il::Il2CppObject, contract = PoolableSerializable_Methods {
        implements {
            crate::GlobalNamespace::IPoolableSerializable,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub _referenceCount: i32,
        }
        consts {
            kPoolSize: i32 = 32i32;
        }
        methods {
            abstract(11) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            static fn GetPool(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Concurrent::ConcurrentBag_1<__il::Gc<crate::GlobalNamespace::IPoolableSerializable>>>;
            ctor fn New();
            static fn NoDomainReloadInit();
            static fn Obtain<T>() -> T;
            virtual(9) fn Release_0() = "Release";
            static fn Release_IPoolableSerializable1(t: __il::Gc<crate::GlobalNamespace::IPoolableSerializable>) = "Release";
            virtual(8) fn Retain();
            abstract(10) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
