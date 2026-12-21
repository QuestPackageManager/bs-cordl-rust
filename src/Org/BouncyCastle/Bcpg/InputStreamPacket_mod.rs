use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+InputStreamPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "InputStreamPacket", feature = "Org+BouncyCastle+Bcpg+InputStreamPacket")]
    class InputStreamPacket: crate::Org::BouncyCastle::Bcpg::Packet {
        fields {
            pub bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>,
        }
        methods {
            inst fn GetInputStream() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>;
            ctor fn New(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
        }
    }
}
