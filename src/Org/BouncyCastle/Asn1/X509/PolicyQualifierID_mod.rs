use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+PolicyQualifierID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "PolicyQualifierID", feature = "Org+BouncyCastle+Asn1+X509+PolicyQualifierID")]
    class PolicyQualifierID: crate::Org::BouncyCastle::Asn1::DerObjectIdentifier {
        consts {
            IdQt: &'static str = "1.3.6.1.5.5.7.2";
        }
        methods {
            ctor fn New(id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(id: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
