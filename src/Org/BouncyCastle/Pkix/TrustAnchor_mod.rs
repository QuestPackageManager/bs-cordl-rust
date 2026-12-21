use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+TrustAnchor")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "TrustAnchor", feature = "Org+BouncyCastle+Pkix+TrustAnchor")]
    class TrustAnchor: __il::Il2CppObject {
        fields {
            pub pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub caName: __il::Gc<__il::Il2CppString>,
            pub caPrincipal: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub trustedCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>,
            pub ncBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub nc: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::NameConstraints>,
        }
        methods {
            ctor fn New_Il2CppString_AsymmetricKeyParameter_Il2CppArray2(caName: __il::Gc<__il::Il2CppString>, pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, nameConstraints: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_X509Certificate_Il2CppArray0(trustedCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, nameConstraints: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_X509Name_AsymmetricKeyParameter_Il2CppArray1(caPrincipal: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, nameConstraints: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppString_AsymmetricKeyParameter_Il2CppArray2(caName: __il::Gc<__il::Il2CppString>, pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, nameConstraints: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_X509Certificate_Il2CppArray0(trustedCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, nameConstraints: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_X509Name_AsymmetricKeyParameter_Il2CppArray1(caPrincipal: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, nameConstraints: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_CA() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_CAName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CAPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn get_GetNameConstraints() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_TrustedCert() -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            inst fn setNameConstraints(bytes: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
