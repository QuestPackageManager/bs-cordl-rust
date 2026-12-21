use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+SymmetricEncIntegrityPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "SymmetricEncIntegrityPacket", feature = "Org+BouncyCastle+Bcpg+SymmetricEncIntegrityPacket")]
    class SymmetricEncIntegrityPacket: crate::Org::BouncyCastle::Bcpg::InputStreamPacket {
        fields {
            pub version: i32,
        }
        methods {
            ctor fn New(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
        }
    }
}
