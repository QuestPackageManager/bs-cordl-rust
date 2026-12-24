use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X500+Style+IetfUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X500.Style", "IetfUtilities", feature = "Org+BouncyCastle+Asn1+X500+Style+IetfUtilities")]
    class IetfUtilities: __il::Il2CppObject, contract = IetfUtilities_Methods {
        methods {
            static fn AtvAreEqual(atv1: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::AttributeTypeAndValue>, atv2: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::AttributeTypeAndValue>) -> bool;
            static fn CanonicalString(value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<__il::Il2CppString>;
            static fn Canonicalize(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn DecodeObject(oValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            ctor fn New();
            static fn RdnAreEqual(rdn1: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::Rdn>, rdn2: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::Rdn>) -> bool;
            static fn StripInternalSpaces(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ValueToString(value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
