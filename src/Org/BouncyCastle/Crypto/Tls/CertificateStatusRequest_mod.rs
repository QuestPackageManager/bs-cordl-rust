use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CertificateStatusRequest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CertificateStatusRequest", feature = "Org+BouncyCastle+Crypto+Tls+CertificateStatusRequest")]
    class CertificateStatusRequest: __il::Il2CppObject {
        fields {
            pub mStatusType: u8,
            pub mRequest: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(7) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            virtual(6) fn GetOcspStatusRequest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::OcspStatusRequest>;
            static fn IsCorrectType(statusType: u8, request: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New(statusType: u8, request: __il::Gc<__il::Il2CppObject>);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatusRequest>;
            inst fn _ctor(statusType: u8, request: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(5) fn get_Request() -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn get_StatusType() -> u8;
        }
    }
}
