use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpMarker")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpMarker", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpMarker")]
    class PgpMarker: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpObject {
        fields {
            pub data: __il::Gc<crate::Org::BouncyCastle::Bcpg::MarkerPacket>,
        }
        methods {
            ctor fn New(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
        }
    }
}
