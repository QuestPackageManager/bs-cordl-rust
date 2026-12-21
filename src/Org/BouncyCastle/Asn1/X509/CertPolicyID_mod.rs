use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+CertPolicyID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "CertPolicyID", feature = "Org+BouncyCastle+Asn1+X509+CertPolicyID")]
    class CertPolicyID: crate::Org::BouncyCastle::Asn1::DerObjectIdentifier {
        methods {
            ctor fn New(id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(id: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
