use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerSequenceGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerSequenceGenerator", feature = "Org+BouncyCastle+Asn1+BerSequenceGenerator")]
    class BerSequenceGenerator: crate::Org::BouncyCastle::Asn1::BerGenerator {
        methods {
            ctor fn New_Stream0(outStream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_i32__cordl_bool1(outStream: __il::Gc<crate::System::IO::Stream>, tagNo: i32, isExplicit: bool);
            inst fn _ctor_Stream0(outStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_i32__cordl_bool1(outStream: __il::Gc<crate::System::IO::Stream>, tagNo: i32, isExplicit: bool) = ".ctor";
        }
    }
}
