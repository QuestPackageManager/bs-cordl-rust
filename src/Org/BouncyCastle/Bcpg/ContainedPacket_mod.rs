use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+ContainedPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "ContainedPacket", feature = "Org+BouncyCastle+Bcpg+ContainedPacket")]
    class ContainedPacket: crate::Org::BouncyCastle::Bcpg::Packet, contract = ContainedPacket_Methods {
        methods {
            abstract(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
