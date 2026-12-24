use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+IStreamGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "IStreamGenerator", feature = "Org+BouncyCastle+Bcpg+OpenPgp+IStreamGenerator")]
    interface IStreamGenerator, contract = IStreamGenerator_Methods {
        methods {
            virtual(0) fn Close();
        }
    }
}
