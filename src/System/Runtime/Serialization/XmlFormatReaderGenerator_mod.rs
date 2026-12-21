use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlFormatReaderGenerator")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatReaderGenerator", feature = "System+Runtime+Serialization+XmlFormatReaderGenerator")]
    class XmlFormatReaderGenerator: __il::Il2CppObject {
        fields {
            pub helper: __il::Gc<crate::System::Runtime::Serialization::XmlFormatReaderGenerator_CriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+XmlFormatReaderGenerator+CriticalHelper")]
            pub CriticalHelper = crate::System::Runtime::Serialization::XmlFormatReaderGenerator_CriticalHelper;
        }
        methods {
            inst fn GenerateClassReader(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassReaderDelegate>;
            inst fn GenerateCollectionReader(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionReaderDelegate>;
            inst fn GenerateGetOnlyCollectionReader(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatGetOnlyCollectionReaderDelegate>;
            ctor fn New();
            static fn UnsafeGetUninitializedObject(id: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlFormatReaderGenerator+CriticalHelper")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatReaderGenerator/CriticalHelper", feature = "System+Runtime+Serialization+XmlFormatReaderGenerator+CriticalHelper")]
    class XmlFormatReaderGenerator_CriticalHelper: __il::Il2CppObject {
        methods {
            inst fn GenerateClassReader(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassReaderDelegate>;
            inst fn GenerateCollectionReader(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionReaderDelegate>;
            inst fn GenerateGetOnlyCollectionReader(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatGetOnlyCollectionReaderDelegate>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
