use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TimeStampResponse")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TimeStampResponse", feature = "Org+BouncyCastle+Tsp+TimeStampResponse")]
    class TimeStampResponse: __il::Il2CppObject {
        fields {
            pub resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TimeStampResp>,
            pub timeStampToken: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampToken>,
        }
        methods {
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetFailInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFailureInfo>;
            inst fn GetStatusString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_Il2CppArray1(resp: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream2(input: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_TimeStampResp0(resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TimeStampResp>);
            inst fn Validate(request: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampRequest>);
            inst fn _ctor_Il2CppArray1(resp: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream2(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_TimeStampResp0(resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TimeStampResp>) = ".ctor";
            inst fn get_Status() -> i32;
            inst fn get_TimeStampToken() -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampToken>;
            static fn readTimeStampResp(input: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TimeStampResp>;
        }
    }
}
