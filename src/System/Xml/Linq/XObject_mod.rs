use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XObject")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XObject", feature = "System+Xml+Linq+XObject")]
    class XObject: __il::Il2CppObject, contract = XObject_Methods {
        implements {
            crate::System::Xml::IXmlLineInfo,
        }
        fields {
            pub parent: __il::Gc<crate::System::Xml::Linq::XContainer>,
            pub annotations: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn AddAnnotation(annotation: __il::Gc<__il::Il2CppObject>);
            inst fn Annotation<T>() -> T;
            inst fn AnnotationForSealedType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetSaveOptionsFromAnnotations() -> crate::System::Xml::Linq::SaveOptions;
            ctor fn New();
            inst fn NotifyChanged(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Xml::Linq::XObjectChangeEventArgs>) -> bool;
            inst fn NotifyChanging(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Xml::Linq::XObjectChangeEventArgs>) -> bool;
            inst fn SetBaseUri(baseUri: __il::Gc<__il::Il2CppString>);
            inst fn SetLineInfo(lineNumber: i32, linePosition: i32);
            inst fn SkipNotify() -> bool;
            inst fn System_Xml_IXmlLineInfo_HasLineInfo() -> bool = "System.Xml.IXmlLineInfo.HasLineInfo";
            inst fn System_Xml_IXmlLineInfo_get_LineNumber() -> i32 = "System.Xml.IXmlLineInfo.get_LineNumber";
            inst fn System_Xml_IXmlLineInfo_get_LinePosition() -> i32 = "System.Xml.IXmlLineInfo.get_LinePosition";
            inst fn _ctor() = ".ctor";
            inst fn get_BaseUri() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HasBaseUri() -> bool;
            abstract(7) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Parent() -> __il::Gc<crate::System::Xml::Linq::XElement>;
        }
    }
}
