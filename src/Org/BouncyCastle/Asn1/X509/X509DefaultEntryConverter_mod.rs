use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+X509DefaultEntryConverter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "X509DefaultEntryConverter", feature = "Org+BouncyCastle+Asn1+X509+X509DefaultEntryConverter")]
    class X509DefaultEntryConverter: crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter {
        methods {
            virtual(4) fn GetConvertedValue(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
