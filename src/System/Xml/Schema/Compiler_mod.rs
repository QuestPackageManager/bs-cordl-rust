use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Compiler")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Compiler", feature = "System+Xml+Schema+Compiler")]
    class Compiler: crate::System::Xml::Schema::BaseProcessor {
        fields {
            pub restrictionErrorMsg: __il::Gc<__il::Il2CppString>,
            pub attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub attributeGroups: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub elements: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub schemaTypes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub groups: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub notations: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub examplars: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub identityConstraints: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub complexTypeStack: __il::Gc<crate::System::Collections::Stack>,
            pub schemasToCompile: __il::Gc<crate::System::Collections::Hashtable>,
            pub importedSchemas: __il::Gc<crate::System::Collections::Hashtable>,
            pub schemaForSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
        }
        methods {
            inst fn BuildParticleContentModel(contentValidator: __il::Gc<crate::System::Xml::Schema::ParticleContentValidator>, particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> bool;
            inst fn CalculateEffectiveTotalRange(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, minOccurs: __il::ByRefMut<crate::System::Decimal>, maxOccurs: __il::ByRefMut<crate::System::Decimal>);
            inst fn CannonicalizeAll(all: __il::Gc<crate::System::Xml::Schema::XmlSchemaAll>, root: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeChoice(choice: __il::Gc<crate::System::Xml::Schema::XmlSchemaChoice>, root: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeElement(element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeGroupRef(groupRef: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupRef>, root: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, root: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizePointlessRoot(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CannonicalizeSequence(sequence: __il::Gc<crate::System::Xml::Schema::XmlSchemaSequence>, root: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CheckAtrributeGroupRestriction(baseAttributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>, derivedAttributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            inst fn CheckParticleDerivation_XmlSchemaComplexType0(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>) = "CheckParticleDerivation";
            inst fn CheckParticleDerivation_XmlSchemaParticle_XmlSchemaParticle1(derivedParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, baseParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) = "CheckParticleDerivation";
            inst fn CheckUnionType(unionMember: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>, memberTypeDefinitions: __il::Gc<crate::System::Collections::ArrayList>, parentType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn CleanupAttribute(attribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>);
            inst fn CleanupAttributeGroup(attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            inst fn CleanupAttributes(attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            inst fn CleanupComplexType(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn CleanupElement(element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
            inst fn CleanupGroup(group: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            inst fn CleanupParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>);
            inst fn CleanupSimpleType(simpleType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn Compile() -> bool;
            inst fn CompileAnyAttributeIntersection(a: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, b: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn CompileAnyAttributeUnion(a: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, b: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn CompileAttribute(xa: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>);
            inst fn CompileAttributeGroup(attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            inst fn CompileBaseMemberTypes(simpleType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>>;
            inst fn CompileComplexContent(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>) -> __il::Gc<crate::System::Xml::Schema::ContentValidator>;
            inst fn CompileComplexContentExtension(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, complexContent: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContent>, complexExtension: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContentExtension>);
            inst fn CompileComplexContentRestriction(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, complexContent: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContent>, complexRestriction: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContentRestriction>);
            inst fn CompileComplexType(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn CompileComplexTypeElements(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn CompileContentTypeParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn CompileElement(xe: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
            inst fn CompileGroup(group: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            inst fn CompileIdentityConstraint(xi: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>);
            inst fn CompileLocalAttributes(baseType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, derivedType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, anyAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, derivedBy: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn CompileParticleElements_XmlSchemaComplexType_XmlSchemaParticle0(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) = "CompileParticleElements";
            inst fn CompileParticleElements_XmlSchemaParticle1(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) = "CompileParticleElements";
            inst fn CompileSimpleContentExtension(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, simpleExtension: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContentExtension>);
            inst fn CompileSimpleContentRestriction(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, simpleRestriction: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContentRestriction>);
            inst fn CompileSimpleType(simpleType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn CompileSubstitutionGroup(substitutionGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaSubstitutionGroup>);
            inst fn CopyPosition(to: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotated>, from: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotated>, copyParent: bool);
            inst fn Execute(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>, schemaCompiledInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>) -> bool;
            inst fn GetAnySchemaType(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            inst fn GetComplexType(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            inst fn GetMappingParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, collection: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>) -> i32;
            inst fn GetSchemaContentType(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, complexContent: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContent>, particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> crate::System::Xml::Schema::XmlSchemaContentType;
            inst fn GetSimpleType(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn ImportAllCompiledSchemas(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>);
            inst fn IsAnyFromAny(derivedAny: __il::Gc<crate::System::Xml::Schema::XmlSchemaAny>, baseAny: __il::Gc<crate::System::Xml::Schema::XmlSchemaAny>) -> bool;
            inst fn IsChoiceFromChoiceSubstGroup(derivedChoice: __il::Gc<crate::System::Xml::Schema::XmlSchemaChoice>, baseChoice: __il::Gc<crate::System::Xml::Schema::XmlSchemaChoice>) -> bool;
            inst fn IsElementFromAny(derivedElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, baseAny: __il::Gc<crate::System::Xml::Schema::XmlSchemaAny>) -> bool;
            inst fn IsElementFromElement(derivedElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, baseElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>) -> bool;
            inst fn IsElementFromGroupBase(derivedElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, baseGroupBase: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>) -> bool;
            inst fn IsFixedEqual(baseDecl: __il::Gc<crate::System::Xml::Schema::SchemaDeclBase>, derivedDecl: __il::Gc<crate::System::Xml::Schema::SchemaDeclBase>) -> bool;
            inst fn IsGroupBaseFromAny(derivedGroupBase: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>, baseAny: __il::Gc<crate::System::Xml::Schema::XmlSchemaAny>) -> bool;
            inst fn IsGroupBaseFromGroupBase(derivedGroupBase: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>, baseGroupBase: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>, skipEmptableOnly: bool) -> bool;
            inst fn IsParticleEmptiable(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> bool;
            inst fn IsProcessContentsRestricted(baseType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, derivedAttributeWildcard: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, baseAttributeWildcard: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>) -> bool;
            inst fn IsSequenceFromAll(derivedSequence: __il::Gc<crate::System::Xml::Schema::XmlSchemaSequence>, baseAll: __il::Gc<crate::System::Xml::Schema::XmlSchemaAll>) -> bool;
            inst fn IsSequenceFromChoice(derivedSequence: __il::Gc<crate::System::Xml::Schema::XmlSchemaSequence>, baseChoice: __il::Gc<crate::System::Xml::Schema::XmlSchemaChoice>) -> bool;
            inst fn IsValidOccurrenceRangeRestriction_Decimal_Decimal_Decimal_Decimal1(minOccurs: crate::System::Decimal, maxOccurs: crate::System::Decimal, baseMinOccurs: crate::System::Decimal, baseMaxOccurs: crate::System::Decimal) -> bool = "IsValidOccurrenceRangeRestriction";
            inst fn IsValidOccurrenceRangeRestriction_XmlSchemaParticle_XmlSchemaParticle0(derivedParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, baseParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> bool = "IsValidOccurrenceRangeRestriction";
            inst fn IsValidRestriction(derivedParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, baseParticle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> bool;
            ctor fn New(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, schemaForSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, compilationSettings: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>);
            inst fn Output(schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>);
            inst fn Prepare(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, cleanup: bool);
            inst fn ProcessSubstitutionGroups();
            inst fn PushComplexType(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn RecursivelyCheckRedefinedAttributeGroups(attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>, baseAttributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            inst fn RecursivelyCheckRedefinedGroups(redefinedGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>, baseGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            inst fn SetDefaultFixed(xa: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>, decl: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>);
            inst fn UpdateSForSSimpleTypes();
            inst fn _ctor(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, schemaForSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, compilationSettings: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>) = ".ctor";
        }
    }
}
