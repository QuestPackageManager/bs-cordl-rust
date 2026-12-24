use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+INetImmutableSerializable_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "INetImmutableSerializable`1", feature = "LiteNetLib+Utils+INetImmutableSerializable_1")]
    interface INetImmutableSerializable_1<T>, contract = INetImmutableSerializable_1_Methods {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
        }
        methods {
            virtual(0) fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> T;
        }
    }
}
