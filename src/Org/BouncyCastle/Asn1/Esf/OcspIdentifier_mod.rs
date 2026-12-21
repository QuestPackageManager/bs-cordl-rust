use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+OcspIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "OcspIdentifier", feature = "Org+BouncyCastle+Asn1+Esf+OcspIdentifier")]
    class OcspIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub ocspResponderID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>,
            pub producedAt: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspIdentifier>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_ResponderID_DateTime1(ocspResponderID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>, producedAt: crate::System::DateTime);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_ResponderID_DateTime1(ocspResponderID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>, producedAt: crate::System::DateTime) = ".ctor";
            inst fn get_OcspResponderID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>;
            inst fn get_ProducedAt() -> crate::System::DateTime;
        }
    }
}
