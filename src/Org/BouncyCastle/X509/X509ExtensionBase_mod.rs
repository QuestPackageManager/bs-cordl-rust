use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509ExtensionBase")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509ExtensionBase", feature = "Org+BouncyCastle+X509+X509ExtensionBase")]
    class X509ExtensionBase: __il::Il2CppObject, contract = X509ExtensionBase_Methods {
        implements {
            crate::Org::BouncyCastle::X509::IX509Extension,
        }
        methods {
            virtual(11) fn GetCriticalExtensionOids() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(9) fn GetExtensionOids(critical: bool) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(12) fn GetExtensionValue_DerObjectIdentifier1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString> = "GetExtensionValue";
            inst fn GetExtensionValue_Il2CppString0(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString> = "GetExtensionValue";
            virtual(10) fn GetNonCriticalExtensionOids() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            abstract(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
