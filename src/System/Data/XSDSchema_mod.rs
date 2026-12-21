use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XSDSchema")]
cordl_type! {
    #[il2cpp("System.Data", "XSDSchema", feature = "System+Data+XSDSchema")]
    class XSDSchema: crate::System::Data::XMLSchema {
        fields {
            pub _schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>,
            pub _dsElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>,
            pub _ds: __il::Gc<crate::System::Data::DataSet>,
            pub _schemaName: __il::Gc<__il::Il2CppString>,
            pub _columnExpressions: __il::Gc<crate::System::Collections::ArrayList>,
            pub _constraintNodes: __il::Gc<crate::System::Collections::Hashtable>,
            pub _refTables: __il::Gc<crate::System::Collections::ArrayList>,
            pub _complexTypes: __il::Gc<crate::System::Collections::ArrayList>,
            pub _annotations: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub _elements: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub _attributes: __il::Gc<crate::System::Collections::Hashtable>,
            pub _elementsTable: __il::Gc<crate::System::Collections::Hashtable>,
            pub _attributeGroups: __il::Gc<crate::System::Collections::Hashtable>,
            pub _schemaTypes: __il::Gc<crate::System::Collections::Hashtable>,
            pub _expressions: __il::Gc<crate::System::Collections::Hashtable>,
            pub _tableDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Data::DataTable>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataTable>>>>>,
            pub _udSimpleTypes: __il::Gc<crate::System::Collections::Hashtable>,
            pub _existingSimpleTypeMap: __il::Gc<crate::System::Collections::Hashtable>,
            pub _fromInference: bool,
        }
        types {
            #[cfg(feature = "System+Data+XSDSchema+NameType")]
            pub NameType = crate::System::Data::XSDSchema_NameType;
        }
        methods {
            inst fn AddTablesToList(tableList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataTable>>>, dt: __il::Gc<crate::System::Data::DataTable>);
            inst fn BuildKey(keyNode: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>, table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn CollectElementsAnnotations_ArrayList1(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, schemaList: __il::Gc<crate::System::Collections::ArrayList>) = "CollectElementsAnnotations";
            inst fn CollectElementsAnnotations_XmlSchema0(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) = "CollectElementsAnnotations";
            inst fn DatasetElementCount(elements: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>) -> i32;
            inst fn FindDatasetElement(elements: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn FindField(table: __il::Gc<crate::System::Data::DataTable>, field: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataColumn>;
            static fn FindNameType(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::XSDSchema_NameType>;
            inst fn FindTypeNode(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotated>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotated>;
            inst fn GetBooleanAttribute(element: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotated>, attrName: __il::Gc<__il::Il2CppString>, defVal: bool) -> bool;
            inst fn GetInstanceName(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotated>) -> __il::Gc<__il::Il2CppString>;
            static fn GetMsdataAttribute(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotated>, ln: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetNamespaceFromPrefix(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetParticle(ct: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>;
            inst fn GetParticleItems(pt: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn GetPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetStringAttribute(element: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotated>, attrName: __il::Gc<__il::Il2CppString>, defVal: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetTableName(key: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetTableNamespace(key: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>) -> __il::Gc<__il::Il2CppString>;
            inst fn HandleAttributeColumn(attrib: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>, table: __il::Gc<crate::System::Data::DataTable>, isBase: bool);
            inst fn HandleAttributeGroup(attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>, table: __il::Gc<crate::System::Data::DataTable>, isBase: bool);
            inst fn HandleAttributes(attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, table: __il::Gc<crate::System::Data::DataTable>, isBase: bool);
            inst fn HandleColumnExpression(instance: __il::Gc<__il::Il2CppObject>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>);
            inst fn HandleComplexType(ct: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, table: __il::Gc<crate::System::Data::DataTable>, tableChildren: __il::Gc<crate::System::Collections::ArrayList>, isNillable: bool);
            inst fn HandleConstraint(keyNode: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>);
            inst fn HandleDataSet(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, isNewDataSet: bool);
            inst fn HandleElementColumn(elem: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, table: __il::Gc<crate::System::Data::DataTable>, isBase: bool);
            inst fn HandleKeyref(keyref: __il::Gc<crate::System::Xml::Schema::XmlSchemaKeyref>);
            inst fn HandleParticle(pt: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, table: __il::Gc<crate::System::Data::DataTable>, tableChildren: __il::Gc<crate::System::Collections::ArrayList>, isBase: bool);
            inst fn HandleRefTableProperties(RefTables: __il::Gc<crate::System::Collections::ArrayList>, element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
            inst fn HandleRelation(node: __il::Gc<crate::System::Xml::XmlElement>, fNested: bool);
            inst fn HandleRelations(ann: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>, fNested: bool);
            inst fn HandleSimpleContentColumn(strType: __il::Gc<__il::Il2CppString>, table: __il::Gc<crate::System::Data::DataTable>, isBase: bool, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>, isNillable: bool);
            inst fn HandleSimpleTypeSimpleContentColumn(typeNode: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>, strType: __il::Gc<__il::Il2CppString>, table: __il::Gc<crate::System::Data::DataTable>, isBase: bool, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>, isNillable: bool);
            inst fn HandleTable(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn HasAttributes(attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>) -> bool;
            inst fn InstantiateSimpleTable(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn InstantiateTable(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>, typeNode: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, isRef: bool) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn IsDatasetParticle(pt: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>) -> bool;
            inst fn IsTable(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>) -> bool;
            static fn IsXsdType(name: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn LoadSchema_DataSet1(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>, ds: __il::Gc<crate::System::Data::DataSet>) = "LoadSchema";
            inst fn LoadSchema_DataTable0(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>, dt: __il::Gc<crate::System::Data::DataTable>) = "LoadSchema";
            ctor fn New();
            inst fn ParseDataType(dt: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            static fn QualifiedName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn SetExtProperties_Il2CppArray0(instance: __il::Gc<__il::Il2CppObject>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>) = "SetExtProperties";
            static fn SetExtProperties_XmlAttributeCollection1(instance: __il::Gc<__il::Il2CppObject>, attrs: __il::Gc<crate::System::Xml::XmlAttributeCollection>) = "SetExtProperties";
            static fn SetProperties(instance: __il::Gc<__il::Il2CppObject>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>);
            static fn TranslateAcceptRejectRule(strRule: __il::Gc<__il::Il2CppString>) -> crate::System::Data::AcceptRejectRule;
            static fn TranslateRule(strRule: __il::Gc<__il::Il2CppString>) -> crate::System::Data::Rule;
            static fn XsdtoClr(xsdTypeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn _ctor() = ".ctor";
            inst fn get_FromInference() -> bool;
            inst fn set_FromInference(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+XSDSchema+NameType")]
cordl_type! {
    #[il2cpp("System.Data", "XSDSchema/NameType", feature = "System+Data+XSDSchema+NameType")]
    class XSDSchema_NameType: __il::Il2CppObject {
        implements {
            crate::System::IComparable,
        }
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(n: __il::Gc<__il::Il2CppString>, t: __il::Gc<crate::System::Type>);
            inst fn _ctor(n: __il::Gc<__il::Il2CppString>, t: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
