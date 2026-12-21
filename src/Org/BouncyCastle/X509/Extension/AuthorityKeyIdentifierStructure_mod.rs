use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Extension+AuthorityKeyIdentifierStructure")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Extension", "AuthorityKeyIdentifierStructure", feature = "Org+BouncyCastle+X509+Extension+AuthorityKeyIdentifierStructure")]
    class AuthorityKeyIdentifierStructure: crate::Org::BouncyCastle::Asn1::X509::AuthorityKeyIdentifier {
        methods {
            static fn FromCertificate(certificate: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            static fn FromKey(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            ctor fn New_Asn1OctetString0(encodedValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_AsymmetricKeyParameter2(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_X509Certificate1(certificate: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn _ctor_Asn1OctetString0(encodedValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_AsymmetricKeyParameter2(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_X509Certificate1(certificate: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) = ".ctor";
        }
    }
}
