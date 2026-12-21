use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerGenerator", feature = "Org+BouncyCastle+Asn1+BerGenerator")]
    class BerGenerator: crate::Org::BouncyCastle::Asn1::Asn1Generator {
        fields {
            pub _tagged: bool,
            pub _isExplicit: bool,
            pub _tagNo: i32,
        }
        methods {
            virtual(4) fn AddObject(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(6) fn Close();
            virtual(5) fn GetRawOutputStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New_Stream0(outStream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_i32__cordl_bool1(outStream: __il::Gc<crate::System::IO::Stream>, tagNo: i32, isExplicit: bool);
            inst fn WriteBerBody(contentStream: __il::Gc<crate::System::IO::Stream>);
            inst fn WriteBerEnd();
            inst fn WriteBerHeader(tag: i32);
            inst fn WriteHdr(tag: i32);
            inst fn _ctor_Stream0(outStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_i32__cordl_bool1(outStream: __il::Gc<crate::System::IO::Stream>, tagNo: i32, isExplicit: bool) = ".ctor";
        }
    }
}
