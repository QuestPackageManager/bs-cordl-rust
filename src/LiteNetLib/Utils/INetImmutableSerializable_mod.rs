use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+INetImmutableSerializable")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "INetImmutableSerializable", feature = "LiteNetLib+Utils+INetImmutableSerializable")]
    interface INetImmutableSerializable, contract = INetImmutableSerializable_Methods {
        methods {
            virtual(0) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
        }
    }
}
