use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TimeStampResponseGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TimeStampResponseGenerator", feature = "Org+BouncyCastle+Tsp+TimeStampResponseGenerator")]
    class TimeStampResponseGenerator: __il::Il2CppObject {
        fields {
            pub status: crate::Org::BouncyCastle::Asn1::Cmp::PkiStatus,
            pub statusStrings: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>,
            pub failInfo: i32,
            pub tokenGenerator: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampTokenGenerator>,
            pub acceptedAlgorithms: __il::Gc<crate::System::Collections::IList>,
            pub acceptedPolicies: __il::Gc<crate::System::Collections::IList>,
            pub acceptedExtensions: __il::Gc<crate::System::Collections::IList>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Tsp+TimeStampResponseGenerator+FailInfo")]
            pub FailInfo = crate::Org::BouncyCastle::Tsp::TimeStampResponseGenerator_FailInfo;
        }
        methods {
            inst fn AddStatusString(statusString: __il::Gc<__il::Il2CppString>);
            inst fn GenerateFailResponse(status: crate::Org::BouncyCastle::Asn1::Cmp::PkiStatus, failInfoField: i32, statusString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampResponse>;
            inst fn Generate_DateTime0(request: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampRequest>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, genTime: crate::System::DateTime) -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampResponse> = "Generate";
            inst fn Generate_DateTimeObject1(request: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampRequest>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, genTime: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>) -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampResponse> = "Generate";
            inst fn GetPkiStatusInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>;
            ctor fn New_IList1(tokenGenerator: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampTokenGenerator>, acceptedAlgorithms: __il::Gc<crate::System::Collections::IList>, acceptedPolicy: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_IList_IList2(tokenGenerator: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampTokenGenerator>, acceptedAlgorithms: __il::Gc<crate::System::Collections::IList>, acceptedPolicies: __il::Gc<crate::System::Collections::IList>, acceptedExtensions: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_TimeStampTokenGenerator_IList0(tokenGenerator: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampTokenGenerator>, acceptedAlgorithms: __il::Gc<crate::System::Collections::IList>);
            inst fn SetFailInfoField(field: i32);
            inst fn _ctor_IList1(tokenGenerator: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampTokenGenerator>, acceptedAlgorithms: __il::Gc<crate::System::Collections::IList>, acceptedPolicy: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_IList_IList2(tokenGenerator: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampTokenGenerator>, acceptedAlgorithms: __il::Gc<crate::System::Collections::IList>, acceptedPolicies: __il::Gc<crate::System::Collections::IList>, acceptedExtensions: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_TimeStampTokenGenerator_IList0(tokenGenerator: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampTokenGenerator>, acceptedAlgorithms: __il::Gc<crate::System::Collections::IList>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TimeStampResponseGenerator+FailInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TimeStampResponseGenerator/FailInfo", feature = "Org+BouncyCastle+Tsp+TimeStampResponseGenerator+FailInfo")]
    class TimeStampResponseGenerator_FailInfo: crate::Org::BouncyCastle::Asn1::DerBitString {
        methods {
            ctor fn New(failInfoValue: i32);
            inst fn _ctor(failInfoValue: i32) = ".ctor";
        }
    }
}
