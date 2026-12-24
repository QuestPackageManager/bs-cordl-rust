use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IAsn1String")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "IAsn1String", feature = "Org+BouncyCastle+Asn1+IAsn1String")]
    interface IAsn1String, contract = IAsn1String_Methods {
        methods {
            virtual(0) fn GetString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
