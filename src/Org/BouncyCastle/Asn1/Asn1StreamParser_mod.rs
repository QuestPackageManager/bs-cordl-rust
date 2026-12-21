use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1StreamParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1StreamParser", feature = "Org+BouncyCastle+Asn1+Asn1StreamParser")]
    class Asn1StreamParser: __il::Il2CppObject {
        fields {
            pub _in: __il::Gc<crate::System::IO::Stream>,
            pub _limit: i32,
            pub tmpBuffers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>,
        }
        methods {
            ctor fn New_Il2CppArray2(encoding: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream0(inStream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Stream_i32_1(inStream: __il::Gc<crate::System::IO::Stream>, limit: i32);
            inst fn ReadImplicit(constructed: bool, tag: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            inst fn ReadIndef(tagValue: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            virtual(4) fn ReadObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            inst fn ReadTaggedObject(constructed: bool, tag: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn ReadVector() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>;
            inst fn Set00Check(enabled: bool);
            inst fn _ctor_Il2CppArray2(encoding: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream0(inStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Stream_i32_1(inStream: __il::Gc<crate::System::IO::Stream>, limit: i32) = ".ctor";
        }
    }
}
