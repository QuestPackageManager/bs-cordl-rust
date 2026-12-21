use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+SymmetricEncDataPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "SymmetricEncDataPacket", feature = "Org+BouncyCastle+Bcpg+SymmetricEncDataPacket")]
    class SymmetricEncDataPacket: crate::Org::BouncyCastle::Bcpg::InputStreamPacket {
        methods {
            ctor fn New(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
        }
    }
}
