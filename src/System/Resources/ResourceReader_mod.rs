use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+ResourceReader")]
cordl_type! {
    #[il2cpp("System.Resources", "ResourceReader", feature = "System+Resources+ResourceReader")]
    class ResourceReader: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::System::Resources::IResourceReader,
        }
        fields {
            pub _store: __il::Gc<crate::System::IO::BinaryReader>,
            pub _resCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::System::Resources::ResourceLocator>>,
            pub _nameSectionOffset: i64,
            pub _dataSectionOffset: i64,
            pub _nameHashes: __il::Gc<__il::Il2CppArray<i32>>,
            pub _nameHashesPtr: __il::Gc<__il::Il2CppObject>,
            pub _namePositions: __il::Gc<__il::Il2CppArray<i32>>,
            pub _namePositionsPtr: __il::Gc<__il::Il2CppObject>,
            pub _typeTable: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::RuntimeType>>>,
            pub _typeNamePositions: __il::Gc<__il::Il2CppArray<i32>>,
            pub _objFormatter: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryFormatter>,
            pub _numResources: i32,
            pub _ums: __il::Gc<crate::System::IO::UnmanagedMemoryStream>,
            pub _version: i32,
        }
        types {
            #[cfg(feature = "System+Resources+ResourceReader+ResourceEnumerator")]
            pub ResourceEnumerator = crate::System::Resources::ResourceReader_ResourceEnumerator;
        }
        methods {
            inst fn AllocateStringForNameIndex(index: i32, dataOffset: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString>;
            inst fn Close();
            inst fn CompareStringEqualsName(name: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn DeserializeObject(typeIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn FindPosForResource(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn FindType(typeIndex: i32) -> __il::Gc<crate::System::RuntimeType>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            inst fn GetEnumeratorInternal() -> __il::Gc<crate::System::Resources::ResourceReader_ResourceEnumerator>;
            inst fn GetNameHash(index: i32) -> i32;
            inst fn GetNamePosition(index: i32) -> i32;
            inst fn GetValueForNameIndex(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn LoadObjectV1(pos: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn LoadObjectV2(pos: i32, typeCode: __il::ByRefMut<crate::System::Resources::ResourceTypeCode>) -> __il::Gc<__il::Il2CppObject>;
            inst fn LoadObject_ByRefMut1(pos: i32, typeCode: __il::ByRefMut<crate::System::Resources::ResourceTypeCode>) -> __il::Gc<__il::Il2CppObject> = "LoadObject";
            inst fn LoadObject_i32_0(pos: i32) -> __il::Gc<__il::Il2CppObject> = "LoadObject";
            inst fn LoadString(pos: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, resCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::System::Resources::ResourceLocator>>);
            inst fn ReadResources();
            static fn ReadUnalignedI4(p: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn SkipString();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _LoadObjectV1(pos: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn _LoadObjectV2(pos: i32, typeCode: __il::ByRefMut<crate::System::Resources::ResourceTypeCode>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ReadResources();
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, resCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::System::Resources::ResourceLocator>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Resources+ResourceReader+ResourceEnumerator")]
cordl_type! {
    #[il2cpp("System.Resources", "ResourceReader/ResourceEnumerator", feature = "System+Resources+ResourceReader+ResourceEnumerator")]
    class ResourceReader_ResourceEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _reader: __il::Gc<crate::System::Resources::ResourceReader>,
            pub _currentIsValid: bool,
            pub _currentName: i32,
            pub _dataPosition: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Resources::ResourceReader>);
            inst fn Reset();
            inst fn _ctor(reader: __il::Gc<crate::System::Resources::ResourceReader>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_DataPosition() -> i32;
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
