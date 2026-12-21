use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+PemParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "PemParser", feature = "Org+BouncyCastle+X509+PemParser")]
    class PemParser: __il::Il2CppObject {
        fields {
            pub _header1: __il::Gc<__il::Il2CppString>,
            pub _header2: __il::Gc<__il::Il2CppString>,
            pub _footer1: __il::Gc<__il::Il2CppString>,
            pub _footer2: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<__il::Il2CppString>);
            inst fn ReadLine(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadPemObject(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            inst fn _ctor(_cordl_type: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
