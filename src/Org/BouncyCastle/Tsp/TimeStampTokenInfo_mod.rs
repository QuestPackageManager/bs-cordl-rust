use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TimeStampTokenInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TimeStampTokenInfo", feature = "Org+BouncyCastle+Tsp+TimeStampTokenInfo")]
    class TimeStampTokenInfo: __il::Il2CppObject {
        fields {
            pub tstInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TstInfo>,
            pub genTime: crate::System::DateTime,
        }
        methods {
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetMessageImprintDigest() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(tstInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TstInfo>);
            inst fn _ctor(tstInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TstInfo>) = ".ctor";
            inst fn get_Accuracy() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::Accuracy>;
            inst fn get_GenTime() -> crate::System::DateTime;
            inst fn get_GenTimeAccuracy() -> __il::Gc<crate::Org::BouncyCastle::Tsp::GenTimeAccuracy>;
            inst fn get_HashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_IsOrdered() -> bool;
            inst fn get_MessageImprintAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Nonce() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Policy() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Tsa() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            inst fn get_TstInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TstInfo>;
        }
    }
}
