use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CertificateStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CertificateStatus", feature = "Org+BouncyCastle+Crypto+Tls+CertificateStatus")]
    class CertificateStatus: __il::Il2CppObject {
        fields {
            pub mStatusType: u8,
            pub mResponse: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(7) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            virtual(6) fn GetOcspResponse() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponse>;
            static fn IsCorrectType(statusType: u8, response: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New(statusType: u8, response: __il::Gc<__il::Il2CppObject>);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatus>;
            inst fn _ctor(statusType: u8, response: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(5) fn get_Response() -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn get_StatusType() -> u8;
        }
    }
}
