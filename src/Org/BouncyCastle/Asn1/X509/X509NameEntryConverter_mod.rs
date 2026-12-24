use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+X509NameEntryConverter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "X509NameEntryConverter", feature = "Org+BouncyCastle+Asn1+X509+X509NameEntryConverter")]
    class X509NameEntryConverter: __il::Il2CppObject, contract = X509NameEntryConverter_Methods {
        methods {
            inst fn CanBePrintable(str: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn ConvertHexEncoded(hexString: __il::Gc<__il::Il2CppString>, offset: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            abstract(4) fn GetConvertedValue(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
