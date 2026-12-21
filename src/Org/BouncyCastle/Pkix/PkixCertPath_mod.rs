use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixCertPath")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixCertPath", feature = "Org+BouncyCastle+Pkix+PkixCertPath")]
    class PkixCertPath: __il::Il2CppObject {
        fields {
            pub certificates: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(5) fn GetEncoded_0() -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            virtual(6) fn GetEncoded_Il2CppString1(encoding: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_ICollection0(certificates: __il::Gc<crate::System::Collections::ICollection>);
            ctor fn New_Stream1(inStream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Stream_Il2CppString2(inStream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<__il::Il2CppString>);
            static fn SortCerts(certs: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::System::Collections::IList>;
            inst fn ToAsn1Object(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn ToDerEncoded(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_ICollection0(certificates: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
            inst fn _ctor_Stream1(inStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Stream_Il2CppString2(inStream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(7) fn get_Certificates() -> __il::Gc<crate::System::Collections::IList>;
            virtual(4) fn get_Encodings() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
