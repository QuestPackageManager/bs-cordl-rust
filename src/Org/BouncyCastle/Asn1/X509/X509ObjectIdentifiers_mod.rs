use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+X509ObjectIdentifiers")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "X509ObjectIdentifiers", feature = "Org+BouncyCastle+Asn1+X509+X509ObjectIdentifiers")]
    class X509ObjectIdentifiers: __il::Il2CppObject, contract = X509ObjectIdentifiers_Methods {
        consts {
            _cordl_ID: &'static str = "2.5.4";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
