use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlFormatReaderInterpreter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatReaderInterpreter", feature = "System+Runtime+Serialization+XmlFormatReaderInterpreter")]
    class XmlFormatReaderInterpreter: __il::Il2CppObject {
        fields {
            pub is_get_only_collection: bool,
            pub classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>,
            pub collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>,
            pub objectLocal: __il::Gc<__il::Il2CppObject>,
            pub objectType: __il::Gc<crate::System::Type>,
            pub xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>,
            pub context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>,
            pub memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub memberNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>,
        }
        methods {
            inst fn CreateObject(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            inst fn GetRequiredMembers_ByRefMut0(contract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>, firstRequiredMember: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<bool>> = "GetRequiredMembers";
            inst fn GetRequiredMembers_Il2CppArray1(contract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>, requiredMembers: __il::Gc<__il::Il2CppArray<bool>>) -> i32 = "GetRequiredMembers";
            inst fn HandleUnexpectedItemInCollection(iterator: __il::ByRefMut<i32>);
            inst fn HasFactoryMethod(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) -> bool;
            inst fn InternalDeserialize(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn InvokeFactoryMethod(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>, objectId: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn InvokeOnDeserialized(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            inst fn InvokeOnDeserializing(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            inst fn IsEndElement() -> bool;
            inst fn IsStartElement_1() -> bool = "IsStartElement";
            inst fn IsStartElement_XmlDictionaryString_XmlDictionaryString0(name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "IsStartElement";
            ctor fn New_ClassDataContract0(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            ctor fn New_CollectionDataContract__cordl_bool1(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>, isGetOnly: bool);
            inst fn ReadClass(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            inst fn ReadCollection(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>);
            inst fn ReadCollectionFromXml(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadCollectionItem(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>, itemType: __il::Gc<crate::System::Type>, itemName: __il::Gc<__il::Il2CppString>, itemNs: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadFromXml(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>, memberNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadGetOnlyCollection(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>);
            inst fn ReadGetOnlyCollectionFromXml(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>);
            inst fn ReadISerializable(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            inst fn ReadMembers_ClassDataContract_ExtensionDataObject0(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>, extensionData: __il::Gc<crate::System::Runtime::Serialization::ExtensionDataObject>) = "ReadMembers";
            inst fn ReadMembers_i32_ClassDataContract_Il2CppArray_ByRefMut_ByRefMut1(index: i32, classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>, requiredMembers: __il::Gc<__il::Il2CppArray<bool>>, memberIndex: __il::ByRefMut<i32>, requiredIndex: __il::ByRefMut<i32>) -> i32 = "ReadMembers";
            inst fn ReadValue(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn StoreCollectionValue(collection: __il::Gc<__il::Il2CppObject>, valueType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>, collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>);
            inst fn TryReadPrimitiveArray(_cordl_type: __il::Gc<crate::System::Type>, itemType: __il::Gc<crate::System::Type>, _cordl_size: i32, readResult: __il::ByRefMut<bool>) -> bool;
            inst fn WrapNullableObject(innerType: __il::Gc<crate::System::Type>, innerValue: __il::Gc<__il::Il2CppObject>, outerType: __il::Gc<crate::System::Type>, nullables: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor_ClassDataContract0(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) = ".ctor";
            inst fn _ctor_CollectionDataContract__cordl_bool1(collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>, isGetOnly: bool) = ".ctor";
        }
    }
}
