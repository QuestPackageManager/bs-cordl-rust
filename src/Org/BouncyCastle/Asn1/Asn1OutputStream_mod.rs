use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1OutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1OutputStream", feature = "Org+BouncyCastle+Asn1+Asn1OutputStream")]
    class Asn1OutputStream: crate::Org::BouncyCastle::Asn1::DerOutputStream {
        methods {
            ctor fn New(os: __il::Gc<crate::System::IO::Stream>);
            virtual(42) fn WriteObject(obj: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(os: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
