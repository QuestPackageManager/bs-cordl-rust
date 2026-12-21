use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+OcspResp")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "OcspResp", feature = "Org+BouncyCastle+Ocsp+OcspResp")]
    class OcspResp: __il::Il2CppObject {
        fields {
            pub resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponse>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetResponseObject() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_Asn1InputStream3(aIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>);
            ctor fn New_Il2CppArray1(resp: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_OcspResponse0(resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponse>);
            ctor fn New_Stream2(inStr: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_Asn1InputStream3(aIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>) = ".ctor";
            inst fn _ctor_Il2CppArray1(resp: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_OcspResponse0(resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponse>) = ".ctor";
            inst fn _ctor_Stream2(inStr: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_Status() -> i32;
        }
    }
}
