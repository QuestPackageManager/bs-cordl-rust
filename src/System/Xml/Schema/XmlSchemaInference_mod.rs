use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaInference")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaInference", feature = "System+Xml+Schema+XmlSchemaInference")]
    class XmlSchemaInference: __il::Il2CppObject {
        fields {
            pub rootSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>,
            pub xtr: __il::Gc<crate::System::Xml::XmlReader>,
            pub nametable: __il::Gc<crate::System::Xml::NameTable>,
            pub TargetNamespace: __il::Gc<__il::Il2CppString>,
            pub NamespaceManager: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub schemaList: __il::Gc<crate::System::Collections::ArrayList>,
            pub occurrence: crate::System::Xml::Schema::XmlSchemaInference_InferenceOption,
            pub typeInference: crate::System::Xml::Schema::XmlSchemaInference_InferenceOption,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+XmlSchemaInference+InferenceOption")]
            pub InferenceOption = crate::System::Xml::Schema::XmlSchemaInference_InferenceOption;
        }
        methods {
            inst fn AddAttribute(localName: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>, childURI: __il::Gc<__il::Il2CppString>, attrValue: __il::Gc<__il::Il2CppString>, bCreatingNewType: bool, parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, addLocation: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, compiledAttributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>;
            inst fn AddElement(localName: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>, childURI: __il::Gc<__il::Il2CppString>, parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, addLocation: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, positionWithinCollection: i32) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn CheckSimpleContentExtension(ct: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContentExtension>;
            inst fn CreateNewElementforChoice(copyElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn CreateXmlSchema(targetNS: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            static fn DateTime(s: __il::Gc<__il::Il2CppString>, bDate: bool, bTime: bool) -> i32;
            inst fn FindAttribute(attributes: __il::Gc<crate::System::Collections::ICollection>, attrName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>;
            inst fn FindAttributeRef(attributes: __il::Gc<crate::System::Collections::ICollection>, attributeName: __il::Gc<__il::Il2CppString>, nsURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>;
            inst fn FindElement(elements: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, elementName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn FindElementRef(elements: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, elementName: __il::Gc<__il::Il2CppString>, nsURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn FindGlobalElement(namespaceURI: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, parentSchema: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchema>>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn FindMatchingElement(bCreatingNewType: bool, xtr: __il::Gc<crate::System::Xml::XmlReader>, ct: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, lastUsedSeqItem: __il::ByRefMut<i32>, bParticleChanged: __il::ByRefMut<bool>, parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, setMaxoccurs: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn GetEffectiveSchemaType(elem: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, bCreatingNewType: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            static fn GetSchemaType(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> i32;
            inst fn InferElement(xse: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, bCreatingNewType: bool, parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn InferSchema(instanceDocument: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>;
            inst fn InferSchema1(instanceDocument: __il::Gc<crate::System::Xml::XmlReader>, schemas: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>;
            static fn InferSimpleType(s: __il::Gc<__il::Il2CppString>, bNeedsRangeCheck: __il::ByRefMut<bool>) -> i32;
            inst fn MakeExistingAttributesOptional(ct: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, attributesInInstance: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            inst fn MoveAttributes_XmlSchemaComplexType_XmlSchemaSimpleContentExtension__cordl_bool1(ct: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, simpleContentExtension: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContentExtension>, bCreatingNewType: bool) = "MoveAttributes";
            inst fn MoveAttributes_XmlSchemaSimpleContentExtension_XmlSchemaComplexType0(scExtension: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContentExtension>, ct: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>) = "MoveAttributes";
            ctor fn New();
            inst fn ProcessAttributes(xse: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchemaElement>>, effectiveSchemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, bCreatingNewType: bool, parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn RefineSimpleType(s: __il::Gc<__il::Il2CppString>, iTypeFlags: __il::ByRefMut<i32>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn SetMinMaxOccurs(el: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, setMaxOccurs: bool);
            inst fn SwitchUseToOptional(attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, attributesInInstance: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            inst fn _ctor() = ".ctor";
            inst fn get_Occurrence() -> crate::System::Xml::Schema::XmlSchemaInference_InferenceOption;
            inst fn set_Occurrence(value: crate::System::Xml::Schema::XmlSchemaInference_InferenceOption);
            inst fn set_TypeInference(value: crate::System::Xml::Schema::XmlSchemaInference_InferenceOption);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaInference+InferenceOption")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaInference/InferenceOption")]
    enum XmlSchemaInference_InferenceOption: i32 {
        Relaxed = 1i32,
        Restricted = 0i32,
    }
}
