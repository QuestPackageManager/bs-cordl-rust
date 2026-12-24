use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+X9ObjectIdentifiers")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "X9ObjectIdentifiers", feature = "Org+BouncyCastle+Asn1+X9+X9ObjectIdentifiers")]
    class X9ObjectIdentifiers: __il::Il2CppObject, contract = X9ObjectIdentifiers_Methods {
        consts {
            AnsiX962: &'static str = "1.2.840.10045";
            IdECSigType: &'static str = "1.2.840.10045.4";
            IdPublicKeyType: &'static str = "1.2.840.10045.2";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
