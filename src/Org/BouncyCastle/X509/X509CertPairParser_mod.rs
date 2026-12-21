use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509CertPairParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509CertPairParser", feature = "Org+BouncyCastle+X509+X509CertPairParser")]
    class X509CertPairParser: __il::Il2CppObject {
        fields {
            pub currentStream: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            ctor fn New();
            inst fn ReadCertPair_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509CertificatePair> = "ReadCertPair";
            inst fn ReadCertPair_Stream1(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509CertificatePair> = "ReadCertPair";
            inst fn ReadCertPairs_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Collections::ICollection> = "ReadCertPairs";
            inst fn ReadCertPairs_Stream1(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::Collections::ICollection> = "ReadCertPairs";
            inst fn ReadDerCrossCertificatePair(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509CertificatePair>;
            inst fn _ctor() = ".ctor";
        }
    }
}
