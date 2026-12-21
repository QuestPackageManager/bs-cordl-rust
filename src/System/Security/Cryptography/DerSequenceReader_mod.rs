use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+DerSequenceReader")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DerSequenceReader", feature = "System+Security+Cryptography+DerSequenceReader")]
    class DerSequenceReader: __il::Il2CppObject {
        fields {
            pub _data: __il::Gc<__il::Il2CppArray<u8>>,
            pub _end: i32,
            pub _position: i32,
            pub _ContentLength_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "System+Security+Cryptography+DerSequenceReader+DerTag")]
            pub DerTag = crate::System::Security::Cryptography::DerSequenceReader_DerTag;
        }
        methods {
            static fn CheckTag(expected: crate::System::Security::Cryptography::DerSequenceReader_DerTag, data: __il::Gc<__il::Il2CppArray<u8>>, position: i32);
            inst fn EatLength() -> i32;
            inst fn EatTag(expected: crate::System::Security::Cryptography::DerSequenceReader_DerTag);
            ctor fn New_DerSequenceReader_DerTag_Il2CppArray_i32_i32_2(tagToEat: crate::System::Security::Cryptography::DerSequenceReader_DerTag, data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32);
            ctor fn New_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32);
            inst fn PeekTag() -> u8;
            inst fn ReadBMPString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadBitString() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadBoolean() -> bool;
            inst fn ReadCollectionWithTag(expected: crate::System::Security::Cryptography::DerSequenceReader_DerTag) -> __il::Gc<crate::System::Security::Cryptography::DerSequenceReader>;
            inst fn ReadContentAsBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadGeneralizedTime() -> crate::System::DateTime;
            inst fn ReadIA5String() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadInteger() -> i32;
            inst fn ReadIntegerBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadNextEncodedValue() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadOctetString() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadOidAsString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadPrintableString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadSequence() -> __il::Gc<crate::System::Security::Cryptography::DerSequenceReader>;
            inst fn ReadSet() -> __il::Gc<crate::System::Security::Cryptography::DerSequenceReader>;
            inst fn ReadT61String() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadTime(timeTag: crate::System::Security::Cryptography::DerSequenceReader_DerTag, formatString: __il::Gc<__il::Il2CppString>) -> crate::System::DateTime;
            inst fn ReadUtcTime() -> crate::System::DateTime;
            inst fn ReadUtf8String() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadX509Date() -> crate::System::DateTime;
            static fn ScanContentLength(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, end: i32, bytesConsumed: __il::ByRefMut<i32>) -> i32;
            inst fn SkipValue();
            static fn TrimTrailingNulls(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_DerSequenceReader_DerTag_Il2CppArray_i32_i32_2(tagToEat: crate::System::Security::Cryptography::DerSequenceReader_DerTag, data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = ".ctor";
            inst fn _ctor_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = ".ctor";
            inst fn get_HasData() -> bool;
            inst fn set_ContentLength(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Security+Cryptography+DerSequenceReader+DerTag")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DerSequenceReader/DerTag")]
    enum DerSequenceReader_DerTag: u8 {
        BMPString = 30u8,
        BitString = 3u8,
        Boolean = 1u8,
        GeneralizedTime = 24u8,
        IA5String = 22u8,
        Integer = 2u8,
        Null = 5u8,
        ObjectIdentifier = 6u8,
        OctetString = 4u8,
        PrintableString = 19u8,
        Sequence = 16u8,
        Set = 17u8,
        T61String = 20u8,
        UTCTime = 23u8,
        UTF8String = 12u8,
    }
}
