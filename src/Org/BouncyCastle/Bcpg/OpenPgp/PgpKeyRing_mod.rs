use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpKeyRing")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpKeyRing", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpKeyRing")]
    class PgpKeyRing: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpObject, contract = PgpKeyRing_Methods {
        methods {
            ctor fn New();
            static fn ReadOptionalTrustPacket(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>;
            static fn ReadSignaturesAndTrust(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) -> __il::Gc<crate::System::Collections::IList>;
            static fn ReadUserIDs(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>, ids: __il::ByRefMut<__il::Gc<crate::System::Collections::IList>>, idTrusts: __il::ByRefMut<__il::Gc<crate::System::Collections::IList>>, idSigs: __il::ByRefMut<__il::Gc<crate::System::Collections::IList>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
