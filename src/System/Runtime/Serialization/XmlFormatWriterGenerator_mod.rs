use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlFormatWriterGenerator")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatWriterGenerator", feature = "System+Runtime+Serialization+XmlFormatWriterGenerator")]
    class XmlFormatWriterGenerator: __il::Il2CppObject {
        fields {
            pub helper: __il::Gc<crate::System::Runtime::Serialization::XmlFormatWriterGenerator_CriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+XmlFormatWriterGenerator+CriticalHelper")]
            pub CriticalHelper = crate::System::Runtime::Serialization::XmlFormatWriterGenerator_CriticalHelper;
        }
        methods {
            inst fn GenerateClassWriter(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassWriterDelegate>;
            inst fn GenerateCollectionWriter(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionWriterDelegate>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlFormatWriterGenerator+CriticalHelper")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatWriterGenerator/CriticalHelper", feature = "System+Runtime+Serialization+XmlFormatWriterGenerator+CriticalHelper")]
    class XmlFormatWriterGenerator_CriticalHelper: __il::Il2CppObject {
        methods {
            inst fn GenerateClassWriter(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassWriterDelegate>;
            inst fn GenerateCollectionWriter(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>) -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionWriterDelegate>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
