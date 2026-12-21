use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509CertificatePair")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509CertificatePair", feature = "Org+BouncyCastle+X509+X509CertificatePair")]
    class X509CertificatePair: __il::Il2CppObject {
        fields {
            pub forward: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>,
            pub reverse: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_CertificatePair1(pair: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificatePair>);
            ctor fn New_X509Certificate_X509Certificate0(forward: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, reverse: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn _ctor_CertificatePair1(pair: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificatePair>) = ".ctor";
            inst fn _ctor_X509Certificate_X509Certificate0(forward: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, reverse: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) = ".ctor";
            inst fn get_Forward() -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            inst fn get_Reverse() -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
        }
    }
}
