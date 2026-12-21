use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Extension+X509ExtensionUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Extension", "X509ExtensionUtilities", feature = "Org+BouncyCastle+X509+Extension+X509ExtensionUtilities")]
    class X509ExtensionUtilities: __il::Il2CppObject {
        methods {
            static fn FromExtensionValue(extensionValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            static fn GetAlternativeName(extVal: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) -> __il::Gc<crate::System::Collections::ICollection>;
            static fn GetIssuerAlternativeNames(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::System::Collections::ICollection>;
            static fn GetSubjectAlternativeNames(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::System::Collections::ICollection>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
