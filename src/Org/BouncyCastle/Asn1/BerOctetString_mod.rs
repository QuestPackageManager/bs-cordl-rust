use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerOctetString")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerOctetString", feature = "Org+BouncyCastle+Asn1+BerOctetString")]
    class BerOctetString: crate::Org::BouncyCastle::Asn1::DerOctetString {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub chunkSize: i32,
            pub octs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>>>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+BerOctetString+ChunkEnumerator")]
            pub ChunkEnumerator = crate::Org::BouncyCastle::Asn1::BerOctetString_ChunkEnumerator;
        }
        methods {
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn FromSequence(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::BerOctetString>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetObjects() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New_IEnumerable0(e: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_Il2CppArray1(str: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray2(octs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>>>);
            ctor fn New_Il2CppArray_Il2CppArray_i32_5(str: __il::Gc<__il::Il2CppArray<u8>>, octs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>>>, chunkSize: i32);
            ctor fn New_Il2CppArray_i32_3(str: __il::Gc<__il::Il2CppArray<u8>>, chunkSize: i32);
            ctor fn New_Il2CppArray_i32_4(octs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>>>, chunkSize: i32);
            static fn ToBytes(octs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ToOctetStringArray(e: __il::Gc<crate::System::Collections::IEnumerable>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>>>;
            inst fn _ctor_IEnumerable0(e: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(str: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray2(octs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>>>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray_i32_5(str: __il::Gc<__il::Il2CppArray<u8>>, octs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>>>, chunkSize: i32) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_3(str: __il::Gc<__il::Il2CppArray<u8>>, chunkSize: i32) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_4(octs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>>>, chunkSize: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerOctetString+ChunkEnumerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerOctetString/ChunkEnumerator", feature = "Org+BouncyCastle+Asn1+BerOctetString+ChunkEnumerator")]
    class BerOctetString_ChunkEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub octets: __il::Gc<__il::Il2CppArray<u8>>,
            pub chunkSize: i32,
            pub currentChunk: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOctetString>,
            pub nextChunkPos: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(octets: __il::Gc<__il::Il2CppArray<u8>>, chunkSize: i32);
            inst fn Reset();
            inst fn _ctor(octets: __il::Gc<__il::Il2CppArray<u8>>, chunkSize: i32) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
