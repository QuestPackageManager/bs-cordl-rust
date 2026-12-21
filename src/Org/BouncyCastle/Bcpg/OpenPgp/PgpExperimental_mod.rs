use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpExperimental")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpExperimental", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpExperimental")]
    class PgpExperimental: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpObject {
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Bcpg::ExperimentalPacket>,
        }
        methods {
            ctor fn New(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
        }
    }
}
