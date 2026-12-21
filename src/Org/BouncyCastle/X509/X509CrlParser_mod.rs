use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509CrlParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509CrlParser", feature = "Org+BouncyCastle+X509+X509CrlParser")]
    class X509CrlParser: __il::Il2CppObject {
        fields {
            pub lazyAsn1: bool,
            pub sCrlData: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub sCrlDataObjectCount: i32,
            pub currentCrlStream: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            virtual(4) fn CreateX509Crl(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>;
            inst fn GetCrl() -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>;
            ctor fn New_0();
            ctor fn New__cordl_bool1(lazyAsn1: bool);
            inst fn ReadCrl_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl> = "ReadCrl";
            inst fn ReadCrl_Stream1(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl> = "ReadCrl";
            inst fn ReadCrls_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Collections::ICollection> = "ReadCrls";
            inst fn ReadCrls_Stream1(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::Collections::ICollection> = "ReadCrls";
            inst fn ReadDerCrl(dIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>;
            inst fn ReadPemCrl(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(lazyAsn1: bool) = ".ctor";
        }
    }
}
