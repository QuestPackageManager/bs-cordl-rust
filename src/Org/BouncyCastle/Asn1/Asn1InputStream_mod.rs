use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1InputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1InputStream", feature = "Org+BouncyCastle+Asn1+Asn1InputStream")]
    class Asn1InputStream: crate::Org::BouncyCastle::Utilities::IO::FilterStream {
        fields {
            pub limit: i32,
            pub tmpBuffers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>,
        }
        methods {
            inst fn BuildObject(tag: i32, tagNo: i32, length: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(43) fn CreateDerSequence(dIn: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerSequence>;
            virtual(44) fn CreateDerSet(dIn: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerSet>;
            static fn CreatePrimitiveDerObject(tagNo: i32, defIn: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>, tmpBuffers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            static fn FindLimit(input: __il::Gc<crate::System::IO::Stream>) -> i32;
            static fn GetBmpCharBuffer(defIn: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            static fn GetBuffer(defIn: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>, tmpBuffers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray2(input: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream0(inputStream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Stream_i32_1(inputStream: __il::Gc<crate::System::IO::Stream>, limit: i32);
            static fn ReadLength(s: __il::Gc<crate::System::IO::Stream>, limit: i32, isParsing: bool) -> i32;
            inst fn ReadObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            static fn ReadTagNumber(s: __il::Gc<crate::System::IO::Stream>, tag: i32) -> i32;
            virtual(42) fn ReadVector(dIn: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>;
            inst fn _ctor_Il2CppArray2(input: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream0(inputStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Stream_i32_1(inputStream: __il::Gc<crate::System::IO::Stream>, limit: i32) = ".ctor";
            virtual(45) fn get_Limit() -> i32;
        }
    }
}
