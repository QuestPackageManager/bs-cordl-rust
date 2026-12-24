use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1Encodable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1Encodable", feature = "Org+BouncyCastle+Asn1+Asn1Encodable")]
    class Asn1Encodable: __il::Il2CppObject, contract = Asn1Encodable_Methods {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        consts {
            Ber: &'static str = "BER";
            Der: &'static str = "DER";
        }
        methods {
            inst fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetDerEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetEncoded_0() -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            inst fn GetEncoded_Il2CppString1(encoding: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            inst fn GetHashCode() -> i32;
            ctor fn New();
            abstract(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor() = ".ctor";
        }
    }
}
