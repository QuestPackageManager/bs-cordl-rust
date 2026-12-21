use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+KeyPurposeID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "KeyPurposeID", feature = "Org+BouncyCastle+Asn1+X509+KeyPurposeID")]
    class KeyPurposeID: crate::Org::BouncyCastle::Asn1::DerObjectIdentifier {
        consts {
            IdKP: &'static str = "1.3.6.1.5.5.7.3";
        }
        methods {
            ctor fn New(id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(id: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
