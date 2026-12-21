use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerOctetStringGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerOctetStringGenerator", feature = "Org+BouncyCastle+Asn1+BerOctetStringGenerator")]
    class BerOctetStringGenerator: crate::Org::BouncyCastle::Asn1::BerGenerator {
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+BerOctetStringGenerator+BufferedBerOctetStream")]
            pub BufferedBerOctetStream = crate::Org::BouncyCastle::Asn1::BerOctetStringGenerator_BufferedBerOctetStream;
        }
        methods {
            inst fn GetOctetOutputStream_0() -> __il::Gc<crate::System::IO::Stream> = "GetOctetOutputStream";
            inst fn GetOctetOutputStream_Il2CppArray2(buf: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::IO::Stream> = "GetOctetOutputStream";
            inst fn GetOctetOutputStream_i32_1(bufSize: i32) -> __il::Gc<crate::System::IO::Stream> = "GetOctetOutputStream";
            ctor fn New_Stream0(outStream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_i32__cordl_bool1(outStream: __il::Gc<crate::System::IO::Stream>, tagNo: i32, isExplicit: bool);
            inst fn _ctor_Stream0(outStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_i32__cordl_bool1(outStream: __il::Gc<crate::System::IO::Stream>, tagNo: i32, isExplicit: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerOctetStringGenerator+BufferedBerOctetStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerOctetStringGenerator/BufferedBerOctetStream", feature = "Org+BouncyCastle+Asn1+BerOctetStringGenerator+BufferedBerOctetStream")]
    class BerOctetStringGenerator_BufferedBerOctetStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub _buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub _off: i32,
            pub _gen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerOctetStringGenerator>,
            pub _derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>,
        }
        methods {
            virtual(21) fn Close();
            ctor fn New(_cordl_gen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerOctetStringGenerator>, buf: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(38) fn Write(buf: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(_cordl_gen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerOctetStringGenerator>, buf: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
