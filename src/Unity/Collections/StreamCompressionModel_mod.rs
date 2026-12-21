use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+StreamCompressionModel")]
cordl_type! {
    #[il2cpp("Unity.Collections", "StreamCompressionModel", feature = "Unity+Collections+StreamCompressionModel")]
    struct StreamCompressionModel {
        fields {
            pub m_Initialized: u8,
            pub encodeTable: crate::Unity::Collections::StreamCompressionModel__encodeTable_e__FixedBuffer,
            pub decodeTable: crate::Unity::Collections::StreamCompressionModel__decodeTable_e__FixedBuffer,
            pub bucketSizes: crate::Unity::Collections::StreamCompressionModel__bucketSizes_e__FixedBuffer,
            pub bucketOffsets: crate::Unity::Collections::StreamCompressionModel__bucketOffsets_e__FixedBuffer,
        }
        consts {
            k_AlphabetSize: i32 = 16i32;
            k_MaxContexts: i32 = 1i32;
            k_MaxHuffmanSymbolLength: i32 = 6i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+StreamCompressionModel+SharedStaticCompressionModel")]
            pub SharedStaticCompressionModel = crate::Unity::Collections::StreamCompressionModel_SharedStaticCompressionModel;
            #[cfg(feature = "Unity+Collections+StreamCompressionModel+_bucketOffsets_e__FixedBuffer")]
            pub _bucketOffsets_e__FixedBuffer = crate::Unity::Collections::StreamCompressionModel__bucketOffsets_e__FixedBuffer;
            #[cfg(feature = "Unity+Collections+StreamCompressionModel+_bucketSizes_e__FixedBuffer")]
            pub _bucketSizes_e__FixedBuffer = crate::Unity::Collections::StreamCompressionModel__bucketSizes_e__FixedBuffer;
            #[cfg(feature = "Unity+Collections+StreamCompressionModel+_decodeTable_e__FixedBuffer")]
            pub _decodeTable_e__FixedBuffer = crate::Unity::Collections::StreamCompressionModel__decodeTable_e__FixedBuffer;
            #[cfg(feature = "Unity+Collections+StreamCompressionModel+_encodeTable_e__FixedBuffer")]
            pub _encodeTable_e__FixedBuffer = crate::Unity::Collections::StreamCompressionModel__encodeTable_e__FixedBuffer;
        }
        methods {
            inst fn CalculateBucket(value: u32) -> i32;
            static fn CheckAlphabetAndMaxCodeLength(alphabetSize: i32, maxCodeLength: i32);
            static fn CheckAlphabetSize(alphabetSize: i32);
            static fn CheckExceedMaxCodeLength(length: i32, maxCodeLength: i32);
            static fn CheckSymbolLength(symbolLengths: crate::Unity::Collections::NativeArray_1<u8>, symbolLengthsOffset: i32, symbol: i32, length: i32);
            static fn GenerateHuffmanCodes(symbolCodes: crate::Unity::Collections::NativeArray_1<u8>, symbolCodesOffset: i32, symbolLengths: crate::Unity::Collections::NativeArray_1<u8>, symbolLengthsOffset: i32, alphabetSize: i32, maxCodeLength: i32);
            static fn GenerateHuffmanDecodeTable(decodeTable: crate::Unity::Collections::NativeArray_1<u16>, decodeTableOffset: i32, symbolLengths: crate::Unity::Collections::NativeArray_1<u8>, symbolCodes: crate::Unity::Collections::NativeArray_1<u8>, alphabetSize: i32, maxCodeLength: i32);
            inst fn GetCompressedSizeInBits(value: u32) -> i32;
            static fn Initialize();
            static fn ReverseBits(value: u32, num_bits: i32) -> u32;
            static fn get_Default() -> crate::Unity::Collections::StreamCompressionModel;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+StreamCompressionModel+SharedStaticCompressionModel"
)]
cordl_type! {
    #[il2cpp("Unity.Collections", "StreamCompressionModel/SharedStaticCompressionModel", feature = "Unity+Collections+StreamCompressionModel+SharedStaticCompressionModel")]
    class StreamCompressionModel_SharedStaticCompressionModel: __il::Il2CppObject {}
}
#[cfg(
    feature = "cordl_class_Unity+Collections+StreamCompressionModel+_bucketOffsets_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("Unity.Collections", "StreamCompressionModel/<bucketOffsets>e__FixedBuffer", feature = "Unity+Collections+StreamCompressionModel+_bucketOffsets_e__FixedBuffer")]
    struct StreamCompressionModel__bucketOffsets_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u32,
            __cordl_padding: crate::__cordl::Padding<60, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+StreamCompressionModel+_bucketSizes_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("Unity.Collections", "StreamCompressionModel/<bucketSizes>e__FixedBuffer", feature = "Unity+Collections+StreamCompressionModel+_bucketSizes_e__FixedBuffer")]
    struct StreamCompressionModel__bucketSizes_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<15, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+StreamCompressionModel+_decodeTable_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("Unity.Collections", "StreamCompressionModel/<decodeTable>e__FixedBuffer", feature = "Unity+Collections+StreamCompressionModel+_decodeTable_e__FixedBuffer")]
    struct StreamCompressionModel__decodeTable_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u16,
            __cordl_padding: crate::__cordl::Padding<126, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+StreamCompressionModel+_encodeTable_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("Unity.Collections", "StreamCompressionModel/<encodeTable>e__FixedBuffer", feature = "Unity+Collections+StreamCompressionModel+_encodeTable_e__FixedBuffer")]
    struct StreamCompressionModel__encodeTable_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u16,
            __cordl_padding: crate::__cordl::Padding<30, u8>,
        }
    }
}
