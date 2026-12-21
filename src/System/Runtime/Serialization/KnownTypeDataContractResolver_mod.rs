use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+KnownTypeDataContractResolver")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "KnownTypeDataContractResolver", feature = "System+Runtime+Serialization+KnownTypeDataContractResolver")]
    class KnownTypeDataContractResolver: crate::System::Runtime::Serialization::DataContractResolver {
        fields {
            pub context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerContext>,
        }
        methods {
            ctor fn New(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerContext>);
            virtual(5) fn ResolveName(typeName: __il::Gc<__il::Il2CppString>, typeNamespace: __il::Gc<__il::Il2CppString>, declaredType: __il::Gc<crate::System::Type>, knownTypeResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) -> __il::Gc<crate::System::Type>;
            virtual(4) fn TryResolveType(_cordl_type: __il::Gc<crate::System::Type>, declaredType: __il::Gc<crate::System::Type>, knownTypeResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>, typeName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>, typeNamespace: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            inst fn _ctor(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerContext>) = ".ctor";
        }
    }
}
