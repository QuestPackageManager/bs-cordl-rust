use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+X509CertificateEntry")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "X509CertificateEntry", feature = "Org+BouncyCastle+Pkcs+X509CertificateEntry")]
    class X509CertificateEntry: crate::Org::BouncyCastle::Pkcs::Pkcs12Entry {
        fields {
            pub cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Hashtable1(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, attributes: __il::Gc<crate::System::Collections::Hashtable>);
            ctor fn New_IDictionary2(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, attributes: __il::Gc<crate::System::Collections::IDictionary>);
            ctor fn New_X509Certificate0(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn _ctor_Hashtable1(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, attributes: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn _ctor_IDictionary2(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, attributes: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn _ctor_X509Certificate0(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) = ".ctor";
            inst fn get_Certificate() -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
        }
    }
}
