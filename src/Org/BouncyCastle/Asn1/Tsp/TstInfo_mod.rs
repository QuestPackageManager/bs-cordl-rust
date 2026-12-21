use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Tsp+TstInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Tsp", "TstInfo", feature = "Org+BouncyCastle+Asn1+Tsp+TstInfo")]
    class TstInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub tsaPolicyId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub messageImprint: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::MessageImprint>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub genTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub accuracy: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::Accuracy>,
            pub ordering: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>,
            pub nonce: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub tsa: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TstInfo>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_MessageImprint_DerInteger_DerGeneralizedTime_Accuracy_DerBoolean_DerInteger_GeneralName_X509Extensions1(tsaPolicyId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, messageImprint: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::MessageImprint>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, genTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, accuracy: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::Accuracy>, ordering: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>, nonce: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, tsa: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_MessageImprint_DerInteger_DerGeneralizedTime_Accuracy_DerBoolean_DerInteger_GeneralName_X509Extensions1(tsaPolicyId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, messageImprint: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::MessageImprint>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, genTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, accuracy: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::Accuracy>, ordering: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>, nonce: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, tsa: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            inst fn get_Accuracy() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::Accuracy>;
            inst fn get_Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_GenTime() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            inst fn get_MessageImprint() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::MessageImprint>;
            inst fn get_Nonce() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Ordering() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>;
            inst fn get_Policy() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Tsa() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
