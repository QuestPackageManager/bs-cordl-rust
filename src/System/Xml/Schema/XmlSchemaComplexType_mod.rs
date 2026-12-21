use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaComplexType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaComplexType", feature = "System+Xml+Schema+XmlSchemaComplexType")]
    class XmlSchemaComplexType: crate::System::Xml::Schema::XmlSchemaType, fields_at = 0x94 {
        fields {
            pub block: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub contentModel: __il::Gc<crate::System::Xml::Schema::XmlSchemaContentModel>,
            pub particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>,
            pub attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub anyAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>,
            pub contentTypeParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>,
            pub blockResolved: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub localElements: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub attributeUses: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub attributeWildcard: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>,
            pub pvFlags: u8,
        }
        methods {
            inst fn ClearCompiledState();
            static fn CloneAttributes(attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            static fn CloneGroupBaseParticles(groupBaseParticles: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            static fn CloneParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            virtual(13) fn Clone_0() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject> = "Clone";
            inst fn Clone_XmlSchema1(parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject> = "Clone";
            inst fn ContainsIdAttribute(findAll: bool) -> bool;
            static fn CreateAnyType(processContents: crate::System::Xml::Schema::XmlSchemaContentProcessing) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            static fn GetResolvedElementForm(parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>) -> crate::System::Xml::Schema::XmlSchemaForm;
            static fn HasAttributeQNameRef(attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>) -> bool;
            static fn HasParticleRef(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, parentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> bool;
            ctor fn New();
            inst fn SetAttributeWildcard(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>);
            inst fn SetAttributes(newAttributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            inst fn SetBlockResolved(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn SetContentTypeParticle(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>);
            inst fn _ctor() = ".ctor";
            inst fn get_AnyAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            static fn get_AnyType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            static fn get_AnyTypeContentValidator() -> __il::Gc<crate::System::Xml::Schema::ContentValidator>;
            inst fn get_AttributeUses() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_AttributeWildcard() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn get_Attributes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_Block() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_BlockResolved() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_ContentModel() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaContentModel>;
            inst fn get_ContentType() -> crate::System::Xml::Schema::XmlSchemaContentType;
            inst fn get_ContentTypeParticle() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn get_IsAbstract() -> bool;
            virtual(14) fn get_IsMixed() -> bool;
            inst fn get_LocalElements() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_Particle() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            static fn get_UntypedAnyType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            inst fn set_AnyAttribute(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>);
            inst fn set_Block(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn set_ContentModel(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaContentModel>);
            inst fn set_HasWildCard(value: bool);
            inst fn set_IsAbstract(value: bool);
            virtual(15) fn set_IsMixed(value: bool);
            inst fn set_Particle(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>);
        }
    }
}
