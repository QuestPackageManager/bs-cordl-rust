use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+IX509Extension")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "IX509Extension", feature = "Org+BouncyCastle+X509+IX509Extension")]
    interface IX509Extension, contract = IX509Extension_Methods {
        methods {
            virtual(0) fn GetCriticalExtensionOids() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(3) fn GetExtensionValue_DerObjectIdentifier1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString> = "GetExtensionValue";
            virtual(2) fn GetExtensionValue_Il2CppString0(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString> = "GetExtensionValue";
            virtual(1) fn GetNonCriticalExtensionOids() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
        }
    }
}
