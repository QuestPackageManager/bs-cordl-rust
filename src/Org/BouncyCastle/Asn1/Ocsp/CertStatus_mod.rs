use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+CertStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "CertStatus", feature = "Org+BouncyCastle+Asn1+Ocsp+CertStatus")]
    class CertStatus: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub tagNo: i32,
            pub value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertStatus>;
            ctor fn New_0();
            ctor fn New_Asn1TaggedObject3(choice: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_RevokedInfo1(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::RevokedInfo>);
            ctor fn New_i32_Asn1Encodable2(tagNo: i32, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Asn1TaggedObject3(choice: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_RevokedInfo1(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::RevokedInfo>) = ".ctor";
            inst fn _ctor_i32_Asn1Encodable2(tagNo: i32, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn get_Status() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            inst fn get_TagNo() -> i32;
        }
    }
}
