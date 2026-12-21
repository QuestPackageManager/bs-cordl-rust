use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Extension+SubjectKeyIdentifierStructure")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Extension", "SubjectKeyIdentifierStructure", feature = "Org+BouncyCastle+X509+Extension+SubjectKeyIdentifierStructure")]
    class SubjectKeyIdentifierStructure: crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier {
        methods {
            static fn FromPublicKey(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            ctor fn New_Asn1OctetString0(encodedValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_AsymmetricKeyParameter1(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn _ctor_Asn1OctetString0(encodedValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_AsymmetricKeyParameter1(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
        }
    }
}
