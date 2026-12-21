use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+ExperimentalPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "ExperimentalPacket", feature = "Org+BouncyCastle+Bcpg+ExperimentalPacket")]
    class ExperimentalPacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub tag: crate::Org::BouncyCastle::Bcpg::PacketTag,
            pub contents: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn GetContents() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(tag: crate::Org::BouncyCastle::Bcpg::PacketTag, bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(tag: crate::Org::BouncyCastle::Bcpg::PacketTag, bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn get_Tag() -> crate::Org::BouncyCastle::Bcpg::PacketTag;
        }
    }
}
