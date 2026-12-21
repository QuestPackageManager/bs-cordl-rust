use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Xml+SecurityParser")]
cordl_type! {
    #[il2cpp("Mono.Xml", "SecurityParser", feature = "Mono+Xml+SecurityParser")]
    class SecurityParser: crate::Mono::Xml::SmallXmlParser {
        implements {
            crate::Mono::Xml::SmallXmlParser_IContentHandler,
        }
        fields {
            pub root: __il::Gc<crate::System::Security::SecurityElement>,
            pub current: __il::Gc<crate::System::Security::SecurityElement>,
            pub stack: __il::Gc<crate::System::Collections::Stack>,
        }
        methods {
            inst fn LoadXml(xml: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OnChars(ch: __il::Gc<__il::Il2CppString>);
            inst fn OnEndElement(name: __il::Gc<__il::Il2CppString>);
            inst fn OnEndParsing(parser: __il::Gc<crate::Mono::Xml::SmallXmlParser>);
            inst fn OnIgnorableWhitespace(s: __il::Gc<__il::Il2CppString>);
            inst fn OnProcessingInstruction(name: __il::Gc<__il::Il2CppString>, text: __il::Gc<__il::Il2CppString>);
            inst fn OnStartElement(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<crate::Mono::Xml::SmallXmlParser_IAttrList>);
            inst fn OnStartParsing(parser: __il::Gc<crate::Mono::Xml::SmallXmlParser>);
            inst fn ToXml() -> __il::Gc<crate::System::Security::SecurityElement>;
            inst fn _ctor() = ".ctor";
        }
    }
}
