use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlCanonicalWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlCanonicalWriter", feature = "System+Xml+XmlCanonicalWriter")]
    class XmlCanonicalWriter: __il::Il2CppObject {
        fields {
            pub writer: __il::Gc<crate::System::Xml::XmlUTF8NodeWriter>,
            pub elementStream: __il::Gc<crate::System::IO::MemoryStream>,
            pub elementBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub elementWriter: __il::Gc<crate::System::Xml::XmlUTF8NodeWriter>,
            pub inStartElement: bool,
            pub depth: i32,
            pub scopes: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlCanonicalWriter_Scope>>,
            pub xmlnsAttributeCount: i32,
            pub xmlnsAttributes: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlCanonicalWriter_XmlnsAttribute>>,
            pub attributeCount: i32,
            pub attributes: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlCanonicalWriter_Attribute>>,
            pub attribute: crate::System::Xml::XmlCanonicalWriter_Attribute,
            pub element: crate::System::Xml::XmlCanonicalWriter_Element,
            pub xmlnsBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub xmlnsOffset: i32,
            pub includeComments: bool,
            pub inclusivePrefixes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlCanonicalWriter+Attribute")]
            pub Attribute = crate::System::Xml::XmlCanonicalWriter_Attribute;
            #[cfg(feature = "System+Xml+XmlCanonicalWriter+AttributeSorter")]
            pub AttributeSorter = crate::System::Xml::XmlCanonicalWriter_AttributeSorter;
            #[cfg(feature = "System+Xml+XmlCanonicalWriter+Element")]
            pub Element = crate::System::Xml::XmlCanonicalWriter_Element;
            #[cfg(feature = "System+Xml+XmlCanonicalWriter+Scope")]
            pub Scope = crate::System::Xml::XmlCanonicalWriter_Scope;
            #[cfg(feature = "System+Xml+XmlCanonicalWriter+XmlnsAttribute")]
            pub XmlnsAttribute = crate::System::Xml::XmlCanonicalWriter_XmlnsAttribute;
        }
        methods {
            inst fn AddAttribute(attribute: __il::ByRefMut<crate::System::Xml::XmlCanonicalWriter_Attribute>);
            inst fn AddXmlnsAttribute(xmlnsAttribute: __il::ByRefMut<crate::System::Xml::XmlCanonicalWriter_XmlnsAttribute>);
            inst fn Close();
            inst fn Compare_ByRefMut_ByRefMut0(xmlnsAttribute1: __il::ByRefMut<crate::System::Xml::XmlCanonicalWriter_XmlnsAttribute>, xmlnsAttribute2: __il::ByRefMut<crate::System::Xml::XmlCanonicalWriter_XmlnsAttribute>) -> i32 = "Compare";
            inst fn Compare_ByRefMut_ByRefMut1(attribute1: __il::ByRefMut<crate::System::Xml::XmlCanonicalWriter_Attribute>, attribute2: __il::ByRefMut<crate::System::Xml::XmlCanonicalWriter_Attribute>) -> i32 = "Compare";
            inst fn Compare_Il2CppArray_i32_i32_Il2CppArray_i32_i32_3(buffer1: __il::Gc<__il::Il2CppArray<u8>>, offset1: i32, length1: i32, buffer2: __il::Gc<__il::Il2CppArray<u8>>, offset2: i32, length2: i32) -> i32 = "Compare";
            inst fn Compare_Il2CppArray_i32_i32_i32_i32_2(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset1: i32, length1: i32, offset2: i32, length2: i32) -> i32 = "Compare";
            inst fn EndElement();
            inst fn EnsureXmlnsBuffer(byteCount: i32);
            inst fn Equals(buffer1: __il::Gc<__il::Il2CppArray<u8>>, offset1: i32, length1: i32, buffer2: __il::Gc<__il::Il2CppArray<u8>>, offset2: i32, length2: i32) -> bool;
            inst fn Flush();
            inst fn IsInclusivePrefix(xmlnsAttribute: __il::ByRefMut<crate::System::Xml::XmlCanonicalWriter_XmlnsAttribute>) -> bool;
            inst fn ResolvePrefix_ByRefMut1(attribute: __il::ByRefMut<crate::System::Xml::XmlCanonicalWriter_Attribute>) = "ResolvePrefix";
            inst fn ResolvePrefix_i32_i32_ByRefMut_ByRefMut0(prefixOffset: i32, prefixLength: i32, nsOffset: __il::ByRefMut<i32>, nsLength: __il::ByRefMut<i32>) = "ResolvePrefix";
            inst fn ResolvePrefixes();
            inst fn SortAttributes();
            inst fn StartElement();
            inst fn ThrowClosed();
            inst fn ThrowIfClosed();
            inst fn WriteCharEntity(ch: i32);
            inst fn WriteComment(value: __il::Gc<__il::Il2CppString>);
            inst fn WriteDeclaration();
            inst fn WriteEndAttribute();
            inst fn WriteEndElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>);
            inst fn WriteEndStartElement(isEmpty: bool);
            inst fn WriteEscapedText_Il2CppArray_i32_i32_1(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "WriteEscapedText";
            inst fn WriteEscapedText_Il2CppArray_i32_i32_2(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "WriteEscapedText";
            inst fn WriteEscapedText_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "WriteEscapedText";
            inst fn WriteStartAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>);
            inst fn WriteStartElement(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>);
            inst fn WriteText_Il2CppArray_i32_i32_1(chars: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "WriteText";
            inst fn WriteText_Il2CppArray_i32_i32_3(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32) = "WriteText";
            inst fn WriteText_Il2CppString2(value: __il::Gc<__il::Il2CppString>) = "WriteText";
            inst fn WriteText_i32_0(ch: i32) = "WriteText";
            inst fn WriteXmlnsAttribute_ByRefMut1(xmlnsAttribute: __il::ByRefMut<crate::System::Xml::XmlCanonicalWriter_XmlnsAttribute>) = "WriteXmlnsAttribute";
            inst fn WriteXmlnsAttribute_Il2CppString_Il2CppString0(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = "WriteXmlnsAttribute";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlCanonicalWriter+Attribute")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlCanonicalWriter/Attribute", feature = "System+Xml+XmlCanonicalWriter+Attribute")]
    struct XmlCanonicalWriter_Attribute {
        fields {
            pub prefixOffset: i32,
            pub prefixLength: i32,
            pub localNameOffset: i32,
            pub localNameLength: i32,
            pub nsOffset: i32,
            pub nsLength: i32,
            pub offset: i32,
            pub length: i32,
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlCanonicalWriter+AttributeSorter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlCanonicalWriter/AttributeSorter", feature = "System+Xml+XmlCanonicalWriter+AttributeSorter")]
    class XmlCanonicalWriter_AttributeSorter: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        fields {
            pub writer: __il::Gc<crate::System::Xml::XmlCanonicalWriter>,
        }
        methods {
            inst fn Compare(obj1: __il::Gc<__il::Il2CppObject>, obj2: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(writer: __il::Gc<crate::System::Xml::XmlCanonicalWriter>);
            inst fn Sort();
            inst fn _ctor(writer: __il::Gc<crate::System::Xml::XmlCanonicalWriter>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlCanonicalWriter+Element")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlCanonicalWriter/Element", feature = "System+Xml+XmlCanonicalWriter+Element")]
    struct XmlCanonicalWriter_Element {
        fields {
            pub prefixOffset: i32,
            pub prefixLength: i32,
            pub localNameOffset: i32,
            pub localNameLength: i32,
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlCanonicalWriter+Scope")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlCanonicalWriter/Scope", feature = "System+Xml+XmlCanonicalWriter+Scope")]
    struct XmlCanonicalWriter_Scope {
        fields {
            pub xmlnsAttributeCount: i32,
            pub xmlnsOffset: i32,
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlCanonicalWriter+XmlnsAttribute")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlCanonicalWriter/XmlnsAttribute", feature = "System+Xml+XmlCanonicalWriter+XmlnsAttribute")]
    struct XmlCanonicalWriter_XmlnsAttribute {
        fields {
            pub prefixOffset: i32,
            pub prefixLength: i32,
            pub nsOffset: i32,
            pub nsLength: i32,
            pub referred: bool,
        }
    }
}
