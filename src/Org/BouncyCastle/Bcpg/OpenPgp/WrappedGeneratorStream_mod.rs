use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+WrappedGeneratorStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "WrappedGeneratorStream", feature = "Org+BouncyCastle+Bcpg+OpenPgp+WrappedGeneratorStream")]
    class WrappedGeneratorStream: crate::Org::BouncyCastle::Utilities::IO::FilterStream {
        fields {
            pub _cordl_gen: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::IStreamGenerator>,
        }
        methods {
            virtual(21) fn Close();
            ctor fn New(_cordl_gen: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::IStreamGenerator>, str: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor(_cordl_gen: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::IStreamGenerator>, str: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
