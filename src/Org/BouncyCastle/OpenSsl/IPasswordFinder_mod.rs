use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+OpenSsl+IPasswordFinder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.OpenSsl", "IPasswordFinder", feature = "Org+BouncyCastle+OpenSsl+IPasswordFinder")]
    interface IPasswordFinder, contract = IPasswordFinder_Methods {
        methods {
            virtual(0) fn GetPassword() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
        }
    }
}
