use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+INetSerializable")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "INetSerializable", feature = "LiteNetLib+Utils+INetSerializable")]
    interface INetSerializable, contract = INetSerializable_Methods {
        methods {
            virtual(1) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(0) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
        }
    }
}
