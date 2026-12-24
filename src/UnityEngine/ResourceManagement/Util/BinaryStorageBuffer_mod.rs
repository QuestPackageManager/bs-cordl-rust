use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer")]
    class BinaryStorageBuffer: __il::Il2CppObject {
        consts {
            kClearFlagsMask: u32 = 1073741823u32;
            kDynamicStringFlag: u32 = 1073741824u32;
            kUnicodeStringFlag: u32 = 2147483648u32;
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+BuiltinTypesSerializer")]
            pub BuiltinTypesSerializer = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_BuiltinTypesSerializer;
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+DynamicString")]
            pub DynamicString = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_DynamicString;
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+ISerializationAdapter")]
            ISerializationAdapter = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter;
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+ISerializationAdapter_1")]
            ISerializationAdapter_1<T> = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter_1<T>;
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+ObjectTypeData")]
            pub ObjectTypeData = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ObjectTypeData;
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Reader")]
            pub Reader = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Reader;
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+TypeSerializer")]
            pub TypeSerializer = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_TypeSerializer;
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Writer")]
            pub Writer = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer;
        }
        methods {
            static fn AddSerializationAdapter(serializationAdapters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>, adapter: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>, forceOverride: bool);
            static fn ComputeHash(pData: __il::Gc<__il::Il2CppObject>, _cordl_size: u64, hash: __il::Gc<__il::Il2CppObject>);
            static fn GetSerializationAdapter(serializationAdapters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>, t: __il::Gc<crate::System::Type>, adapter: __il::ByRefMut<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+BuiltinTypesSerializer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/BuiltinTypesSerializer", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+BuiltinTypesSerializer")]
    class BinaryStorageBuffer_BuiltinTypesSerializer: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter,
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter_1<__il::Gc<__il::Il2CppString>>,
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter_1<bool>,
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter_1<crate::UnityEngine::Hash128>,
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter_1<i32>,
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter_1<i64>,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+BuiltinTypesSerializer+ObjectToStringRemap")]
            pub ObjectToStringRemap = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_BuiltinTypesSerializer_ObjectToStringRemap;
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Reader>, t: __il::Gc<crate::System::Type>, offset: u32, _cordl_size: __il::ByRefMut<u32>) -> __il::Gc<__il::Il2CppObject>;
            inst fn FindBestSeparator(str: __il::Gc<__il::Il2CppString>, seps: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Il2CppChar;
            ctor fn New();
            inst fn Serialize(writer: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer>, val: __il::Gc<__il::Il2CppObject>) -> u32;
            inst fn _ctor() = ".ctor";
            inst fn get_Dependencies() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+BuiltinTypesSerializer+ObjectToStringRemap"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/BuiltinTypesSerializer/ObjectToStringRemap", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+BuiltinTypesSerializer+ObjectToStringRemap")]
    struct BinaryStorageBuffer_BuiltinTypesSerializer_ObjectToStringRemap {
        fields {
            pub stringId: u32,
            pub separator: __il::Il2CppChar,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+DynamicString"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/DynamicString", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+DynamicString")]
    struct BinaryStorageBuffer_DynamicString {
        fields {
            pub stringId: u32,
            pub nextId: u32,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+ISerializationAdapter"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/ISerializationAdapter", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+ISerializationAdapter")]
    interface BinaryStorageBuffer_ISerializationAdapter, contract = BinaryStorageBuffer_ISerializationAdapter_Methods {
        methods {
            virtual(2) fn Deserialize(reader: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Reader>, t: __il::Gc<crate::System::Type>, offset: u32, _cordl_size: __il::ByRefMut<u32>) -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn Serialize(writer: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer>, val: __il::Gc<__il::Il2CppObject>) -> u32;
            virtual(0) fn get_Dependencies() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+ISerializationAdapter_1"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/ISerializationAdapter`1", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+ISerializationAdapter_1")]
    interface BinaryStorageBuffer_ISerializationAdapter_1<T>, contract = BinaryStorageBuffer_ISerializationAdapter_1_Methods {
        implements {
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+ObjectTypeData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/ObjectTypeData", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+ObjectTypeData")]
    struct BinaryStorageBuffer_ObjectTypeData {
        fields {
            pub typeId: u32,
            pub objectId: u32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Reader")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/Reader", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Reader")]
    class BinaryStorageBuffer_Reader: __il::Il2CppObject {
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_Adapters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>,
            pub m_Cache: crate::UnityEngine::ResourceManagement::Util::LRUCache_2<u32, __il::Gc<__il::Il2CppObject>>,
            pub m_MinCachedObjectSize: u32,
            pub stringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Reader+StringCreationState")]
            pub StringCreationState = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Reader_StringCreationState;
        }
        methods {
            inst fn AddSerializationAdapter(a: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>);
            inst fn ComputeStringLength(id: u32, sep: __il::Il2CppChar) -> i32;
            inst fn GetAutoEncodedStringLength(id: u32) -> i32;
            inst fn GetBuffer() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetCacheStats(reqCount: __il::ByRefMut<i32>, reqHits: __il::ByRefMut<i32>);
            inst fn GetDynamicStringLength(id: u32, sep: __il::Il2CppChar) -> i32;
            inst fn GetStringLengthInternal(offset: u32, enc: __il::Gc<crate::System::Text::Encoding>) -> i32;
            inst fn Init(data: __il::Gc<__il::Il2CppArray<u8>>, maxCachedObjects: i32, minCachedObjSize: u32, adapters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>);
            ctor fn New_Il2CppArray_i32_u32_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>, maxCachedObjects: i32, minCachedObjSize: u32, adapters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>);
            ctor fn New_Stream_u32_i32_u32_Il2CppArray1(inputStream: __il::Gc<crate::System::IO::Stream>, bufferSize: u32, maxCachedObjects: i32, minCachedObjSize: u32, adapters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>);
            inst fn ProcessObjectArray<T, C>(id: u32, _cordl_size: __il::ByRefMut<u32>, context: C, procFunc: __il::Gc<crate::System::Action_4<T, C, i32, i32>>, cacheValues: bool) -> u32;
            inst fn ReadAutoEncodedString(id: u32, _cordl_size: __il::ByRefMut<u32>, cacheValue: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadDynamicString(id: u32, _cordl_size: __il::ByRefMut<u32>, sep: __il::Il2CppChar, cacheValue: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadObjectArray_ByRefMut_u32_ByRefMut0<T>(results: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<T>>>, id: u32, _cordl_size: __il::ByRefMut<u32>, cacheValues: bool) -> u32 = "ReadObjectArray";
            inst fn ReadObjectArray_Type_u32_ByRefMut__cordl_bool2(t: __il::Gc<crate::System::Type>, id: u32, _cordl_size: __il::ByRefMut<u32>, cacheValues: bool, cacheFullArray: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "ReadObjectArray";
            inst fn ReadObjectArray_u32_ByRefMut__cordl_bool1(id: u32, _cordl_size: __il::ByRefMut<u32>, cacheValues: bool, cacheFullArray: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "ReadObjectArray";
            inst fn ReadObjectArray_u32_ByRefMut__cordl_bool3<T>(id: u32, _cordl_size: __il::ByRefMut<u32>, cacheValues: bool, cacheFullArray: bool) -> __il::Gc<__il::Il2CppArray<T>> = "ReadObjectArray";
            inst fn ReadObject_Type_u32_ByRefMut__cordl_bool2(t: __il::Gc<crate::System::Type>, id: u32, _cordl_size: __il::ByRefMut<u32>, cacheValue: bool) -> __il::Gc<__il::Il2CppObject> = "ReadObject";
            inst fn ReadObject_u32_ByRefMut__cordl_bool0(id: u32, _cordl_size: __il::ByRefMut<u32>, cacheValue: bool) -> __il::Gc<__il::Il2CppObject> = "ReadObject";
            inst fn ReadObject_u32_ByRefMut__cordl_bool1<T>(id: u32, _cordl_size: __il::ByRefMut<u32>, cacheValue: bool) -> T = "ReadObject";
            inst fn ReadString(id: u32, _cordl_size: __il::ByRefMut<u32>, sep: __il::Il2CppChar, cacheValue: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadStringInternal(offset: u32, _cordl_size: __il::ByRefMut<u32>, enc: __il::Gc<crate::System::Text::Encoding>, cacheValue: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadValue<T>(id: u32, _cordl_size: __il::ByRefMut<u32>) -> T;
            inst fn ReadValueArray<T>(id: u32, readSize: __il::ByRefMut<u32>, cacheValue: bool) -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn ResetCache(maxCachedObjects: i32, minCachedObjSize: u32);
            inst fn TryGetCachedValue_Type_u32_ByRefMut0(t: __il::Gc<crate::System::Type>, offset: u32, val: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool = "TryGetCachedValue";
            inst fn TryGetCachedValue_u32_ByRefMut1<T>(offset: u32, val: __il::ByRefMut<T>) -> bool = "TryGetCachedValue";
            inst fn _ReadDynamicString_b__33_0(chars: crate::System::Span_1<__il::Il2CppChar>, state: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Reader_StringCreationState>) = "<ReadDynamicString>b__33_0";
            inst fn _ctor_Il2CppArray_i32_u32_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>, maxCachedObjects: i32, minCachedObjSize: u32, adapters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>) = ".ctor";
            inst fn _ctor_Stream_u32_i32_u32_Il2CppArray1(inputStream: __il::Gc<crate::System::IO::Stream>, bufferSize: u32, maxCachedObjects: i32, minCachedObjSize: u32, adapters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Reader+StringCreationState"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/Reader/StringCreationState", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Reader+StringCreationState")]
    class BinaryStorageBuffer_Reader_StringCreationState: __il::Il2CppObject {
        fields {
            pub id: u32,
            pub sep: __il::Il2CppChar,
            pub length: i32,
            pub _cordl_size: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+TypeSerializer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/TypeSerializer", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+TypeSerializer")]
    class BinaryStorageBuffer_TypeSerializer: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter,
            crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter_1<__il::Gc<crate::System::Type>>,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+TypeSerializer+Data")]
            pub Data = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_TypeSerializer_Data;
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Reader>, _cordl_type: __il::Gc<crate::System::Type>, offset: u32, _cordl_size: __il::ByRefMut<u32>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn Serialize(writer: __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer>, val: __il::Gc<__il::Il2CppObject>) -> u32;
            inst fn _ctor() = ".ctor";
            inst fn get_Dependencies() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+TypeSerializer+Data"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/TypeSerializer/Data", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+TypeSerializer+Data")]
    struct BinaryStorageBuffer_TypeSerializer_Data {
        fields {
            pub assemblyId: u32,
            pub classId: u32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Writer")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/Writer", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Writer")]
    class BinaryStorageBuffer_Writer: __il::Il2CppObject {
        fields {
            pub totalBytes: u32,
            pub defaulChunkSize: u32,
            pub chunks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer_Chunk>>>,
            pub existingValues: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::Hash128, u32>>,
            pub serializationAdapters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Writer+Chunk")]
            pub Chunk = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer_Chunk;
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Writer+StringParts")]
            pub StringParts = crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer_StringParts;
        }
        methods {
            static fn ComputeStringSize(str: __il::Gc<__il::Il2CppString>, isUnicode: __il::ByRefMut<bool>) -> u32;
            inst fn FindChunkWithSpace(length: u32) -> __il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer_Chunk>;
            static fn IsUnicode(str: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(chunkSize: i32, adapters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>);
            inst fn RecurseDynamicStringParts(parts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_Writer_StringParts>>, index: i32, sep: __il::Il2CppChar, minSize: u32) -> u32;
            inst fn ReserveInternal(dataSize: u32, prefixSize: bool) -> u32;
            inst fn Reserve_0<T>() -> u32 = "Reserve";
            inst fn Reserve_u32_1<T>(count: u32) -> u32 = "Reserve";
            inst fn SerializeToByteArray() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn SerializeToStream(str: __il::Gc<crate::System::IO::Stream>) -> u32;
            inst fn WriteAutoEncodedString(str: __il::Gc<__il::Il2CppString>) -> u32;
            inst fn WriteDynamicString(str: __il::Gc<__il::Il2CppString>, sep: __il::Il2CppChar) -> u32;
            inst fn WriteInternal_Il2CppObject_u32__cordl_bool0(pData: __il::Gc<__il::Il2CppObject>, dataSize: u32, prefixSize: bool) -> u32 = "WriteInternal";
            inst fn WriteInternal_u32_Il2CppObject_u32__cordl_bool1(id: u32, pData: __il::Gc<__il::Il2CppObject>, dataSize: u32, prefixSize: bool) = "WriteInternal";
            inst fn WriteObject(obj: __il::Gc<__il::Il2CppObject>, serializeTypeData: bool) -> u32;
            inst fn WriteObjects<T>(objs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, serizalizeTypeData: bool) -> u32;
            inst fn WriteString(str: __il::Gc<__il::Il2CppString>, sep: __il::Il2CppChar) -> u32;
            inst fn WriteStringInternal(val: __il::Gc<__il::Il2CppString>, enc: __il::Gc<crate::System::Text::Encoding>) -> u32;
            inst fn WriteUnicodeString(str: __il::Gc<__il::Il2CppString>) -> u32;
            inst fn Write_ByRef0<T>(val: __il::ByRef<T>) -> u32 = "Write";
            inst fn Write_Il2CppArray__cordl_bool4<T>(values: __il::Gc<__il::Il2CppArray<T>>, hashElements: bool) -> u32 = "Write";
            inst fn Write_T1<T>(val: T) -> u32 = "Write";
            inst fn Write_u32_ByRef2<T>(offset: u32, val: __il::ByRef<T>) -> u32 = "Write";
            inst fn Write_u32_Il2CppArray__cordl_bool5<T>(offset: u32, values: __il::Gc<__il::Il2CppArray<T>>, hashElements: bool) -> u32 = "Write";
            inst fn Write_u32_T3<T>(offset: u32, val: T) -> u32 = "Write";
            inst fn _ctor(chunkSize: i32, adapters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ResourceManagement::Util::BinaryStorageBuffer_ISerializationAdapter>>>) = ".ctor";
            inst fn get_Length() -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Writer+Chunk")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/Writer/Chunk", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Writer+Chunk")]
    class BinaryStorageBuffer_Writer_Chunk: __il::Il2CppObject {
        fields {
            pub position: u32,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Writer+StringParts"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BinaryStorageBuffer/Writer/StringParts", feature = "UnityEngine+ResourceManagement+Util+BinaryStorageBuffer+Writer+StringParts")]
    struct BinaryStorageBuffer_Writer_StringParts {
        fields {
            pub str: __il::Gc<__il::Il2CppString>,
            pub dataSize: u32,
            pub isUnicode: bool,
        }
    }
}
