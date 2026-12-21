use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Tsp+TimeStampReq")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Tsp", "TimeStampReq", feature = "Org+BouncyCastle+Asn1+Tsp+TimeStampReq")]
    class TimeStampReq: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub messageImprint: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::MessageImprint>,
            pub tsaPolicy: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub nonce: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub certReq: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TimeStampReq>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_MessageImprint_DerObjectIdentifier_DerInteger_DerBoolean_X509Extensions1(messageImprint: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::MessageImprint>, tsaPolicy: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, nonce: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, certReq: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_MessageImprint_DerObjectIdentifier_DerInteger_DerBoolean_X509Extensions1(messageImprint: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::MessageImprint>, tsaPolicy: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, nonce: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, certReq: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            inst fn get_CertReq() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>;
            inst fn get_Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_MessageImprint() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::MessageImprint>;
            inst fn get_Nonce() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_ReqPolicy() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
