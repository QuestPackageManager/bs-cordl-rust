use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Icao+DataGroupHash")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Icao", "DataGroupHash", feature = "Org+BouncyCastle+Asn1+Icao+DataGroupHash")]
    class DataGroupHash: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub dataGroupNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub dataGroupHashValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Icao::DataGroupHash>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_i32_Asn1OctetString1(dataGroupNumber: i32, dataGroupHashValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_i32_Asn1OctetString1(dataGroupNumber: i32, dataGroupHashValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_DataGroupHashValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_DataGroupNumber() -> i32;
        }
    }
}
