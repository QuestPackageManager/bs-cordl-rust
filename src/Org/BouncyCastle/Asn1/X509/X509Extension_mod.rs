use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+X509Extension")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "X509Extension", feature = "Org+BouncyCastle+Asn1+X509+X509Extension")]
    class X509Extension: __il::Il2CppObject {
        fields {
            pub critical: bool,
            pub value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn ConvertValueToObject(ext: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extension>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetParsedValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            ctor fn New_DerBoolean0(critical: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New__cordl_bool1(critical: bool, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            inst fn _ctor_DerBoolean0(critical: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor__cordl_bool1(critical: bool, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_IsCritical() -> bool;
            inst fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
        }
    }
}
