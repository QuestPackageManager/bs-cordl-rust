use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1Object")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1Object", feature = "Org+BouncyCastle+Asn1+Asn1Object")]
    class Asn1Object: crate::Org::BouncyCastle::Asn1::Asn1Encodable, contract = Asn1Object_Methods {
        methods {
            abstract(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            abstract(8) fn Asn1GetHashCode() -> i32;
            inst fn CallAsn1Equals(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            inst fn CallAsn1GetHashCode() -> i32;
            abstract(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn FromByteArray(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            static fn FromStream(inStr: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            ctor fn New();
            inst fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor() = ".ctor";
        }
    }
}
