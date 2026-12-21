use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+OcspStatusRequest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "OcspStatusRequest", feature = "Org+BouncyCastle+Crypto+Tls+OcspStatusRequest")]
    class OcspStatusRequest: __il::Il2CppObject {
        fields {
            pub mResponderIDList: __il::Gc<crate::System::Collections::IList>,
            pub mRequestExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            virtual(6) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(responderIDList: __il::Gc<crate::System::Collections::IList>, requestExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::OcspStatusRequest>;
            inst fn _ctor(responderIDList: __il::Gc<crate::System::Collections::IList>, requestExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            virtual(5) fn get_RequestExtensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            virtual(4) fn get_ResponderIDList() -> __il::Gc<crate::System::Collections::IList>;
        }
    }
}
