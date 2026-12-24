use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+IBcpgKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "IBcpgKey", feature = "Org+BouncyCastle+Bcpg+IBcpgKey")]
    interface IBcpgKey, contract = IBcpgKey_Methods {
        methods {
            virtual(0) fn get_Format() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
