use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaCollectionCompiler")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaCollectionCompiler", feature = "System+Xml+Schema+SchemaCollectionCompiler")]
    class SchemaCollectionCompiler: crate::System::Xml::Schema::BaseProcessor {
        fields {
            pub compileContentModel: bool,
            pub examplars: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub complexTypeStack: __il::Gc<crate::System::Collections::Stack>,
            pub schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
        }
        methods {
            inst fn BuildParticleContentModel(contentValidator: __il::Gc<crate::System::Xml::Schema::ParticleContentValidator>, particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>);
            inst fn CalculateEffectiveTotalRange(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, minOccurs: __il::ByRefMut<crate::System::Decimal>, maxOccurs: __il::ByRefMut<crate::System::Decimal>);
            inst fn CalculateSequenceRange(sequence: __il::Gc<crate::System::Xml::Schema::XmlSchemaSequence>, minOccurs: __il::ByRefMut<crate::System::Decimal>, maxOccurs: __il::ByRefMut<crate::System::Decimal>);
            inst fn CannonicalizeAll(all: __il::Gc<crate::System::Xml::Schema::XmlSchemaAll>, root: bool, substitution: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeChoice(choice: __il::Gc<crate::System::Xml::Schema::XmlSchemaChoice>, root: bool, substitution: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeElement(element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, substitution: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeGroupRef(groupRef: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupRef>, root: bool, substitution: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, root: bool, substitution: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeSequence(sequence: __il::Gc<crate::System::Xml::Schema::XmlSchemaSequence>, root: bool, substitution: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CheckParticleDerivation(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn CheckSubstitutionGroup(substitutionGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaSubstitutionGroup>);
            inst fn CheckUnionType(unionMember: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>, memberTypeDefinitions: __il::Gc<crate::System::Collections::ArrayList>, parentType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            static fn CleanupAttribute(attribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>);
            static fn CleanupAttributeGroup(attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            static fn CleanupAttributes(attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            static fn CleanupComplexType(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            static fn CleanupElement(element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
            static fn CleanupGroup(group: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            static fn CleanupParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>);
            static fn CleanupSimpleType(simpleType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn Cleanup_0() = "Cleanup";
            static fn Cleanup_XmlSchema1(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) = "Cleanup";
            inst fn Compile();
            inst fn CompileAnyAttributeIntersection(a: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, b: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn CompileAnyAttributeUnion(a: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, b: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn CompileAttribute(xa: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>);
            inst fn CompileAttributeGroup(attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            inst fn CompileBaseMemberTypes(simpleType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>>;
            inst fn CompileCompexTypeElements(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn CompileComplexContent(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>) -> __il::Gc<crate::System::Xml::Schema::ContentValidator>;
            inst fn CompileComplexContentExtension(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, complexContent: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContent>, complexExtension: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContentExtension>);
            inst fn CompileComplexContentRestriction(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, complexContent: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContent>, complexRestriction: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContentRestriction>);
            inst fn CompileComplexType(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn CompileContentTypeParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, substitution: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CompileElement(xe: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
            inst fn CompileGroup(group: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            inst fn CompileIdentityConstraint(xi: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>);
            inst fn CompileLocalAttributes(baseType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, derivedType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, anyAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, derivedBy: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn CompileParticleElements(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>);
            inst fn CompileSimpleContentExtension(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, simpleExtension: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContentExtension>);
            inst fn CompileSimpleContentRestriction(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, simpleRestriction: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContentRestriction>);
            inst fn CompileSimpleType(simpleType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn CompileSubstitutionGroup(substitutionGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaSubstitutionGroupV1Compat>);
            inst fn Execute(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, compileContentModel: bool) -> bool;
            inst fn GetAnySchemaType(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            inst fn GetComplexType(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            inst fn GetMappingParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, collection: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>) -> i32;
            inst fn GetSchemaContentType(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, complexContent: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContent>, particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> crate::System::Xml::Schema::XmlSchemaContentType;
            inst fn GetSimpleType(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn IsAnyFromAny(derivedAny: __il::Gc<crate::System::Xml::Schema::XmlSchemaAny>, baseAny: __il::Gc<crate::System::Xml::Schema::XmlSchemaAny>) -> bool;
            inst fn IsElementFromAny(derivedElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, baseAny: __il::Gc<crate::System::Xml::Schema::XmlSchemaAny>) -> bool;
            inst fn IsElementFromElement(derivedElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, baseElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>) -> bool;
            inst fn IsElementFromGroupBase(derivedElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, baseGroupBase: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>, skipEmptableOnly: bool) -> bool;
            inst fn IsGroupBaseFromAny(derivedGroupBase: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>, baseAny: __il::Gc<crate::System::Xml::Schema::XmlSchemaAny>) -> bool;
            inst fn IsGroupBaseFromGroupBase(derivedGroupBase: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>, baseGroupBase: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>, skipEmptableOnly: bool) -> bool;
            inst fn IsParticleEmptiable(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> bool;
            inst fn IsSequenceFromAll(derivedSequence: __il::Gc<crate::System::Xml::Schema::XmlSchemaSequence>, baseAll: __il::Gc<crate::System::Xml::Schema::XmlSchemaAll>) -> bool;
            inst fn IsSequenceFromChoice(derivedSequence: __il::Gc<crate::System::Xml::Schema::XmlSchemaSequence>, baseChoice: __il::Gc<crate::System::Xml::Schema::XmlSchemaChoice>) -> bool;
            inst fn IsValidOccurrenceRangeRestriction_Decimal_Decimal_Decimal_Decimal1(minOccurs: crate::System::Decimal, maxOccurs: crate::System::Decimal, baseMinOccurs: crate::System::Decimal, baseMaxOccurs: crate::System::Decimal) -> bool = "IsValidOccurrenceRangeRestriction";
            inst fn IsValidOccurrenceRangeRestriction_XmlSchemaParticle_XmlSchemaParticle0(derivedParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, baseParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> bool = "IsValidOccurrenceRangeRestriction";
            inst fn IsValidRestriction(derivedParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, baseParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> bool;
            ctor fn New(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn Output(schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>);
            inst fn Prepare();
            inst fn PushComplexType(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn _ctor(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>) = ".ctor";
        }
    }
}
