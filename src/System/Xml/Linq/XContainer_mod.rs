use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XContainer")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XContainer", feature = "System+Xml+Linq+XContainer")]
    class XContainer: crate::System::Xml::Linq::XNode, contract = XContainer_Methods {
        fields {
            pub content: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Xml+Linq+XContainer+ContentReader")]
            pub ContentReader = crate::System::Xml::Linq::XContainer_ContentReader;
        }
        methods {
            inst fn Add(content: __il::Gc<__il::Il2CppObject>);
            virtual(11) fn AddAttribute(a: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            virtual(12) fn AddAttributeSkipNotify(a: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            inst fn AddContentSkipNotify(content: __il::Gc<__il::Il2CppObject>);
            inst fn AddNode(n: __il::Gc<crate::System::Xml::Linq::XNode>);
            inst fn AddNodeSkipNotify(n: __il::Gc<crate::System::Xml::Linq::XNode>);
            inst fn AddString(s: __il::Gc<__il::Il2CppString>);
            inst fn AddStringSkipNotify(s: __il::Gc<__il::Il2CppString>);
            inst fn AppendNode(n: __il::Gc<crate::System::Xml::Linq::XNode>);
            inst fn AppendNodeSkipNotify(n: __il::Gc<crate::System::Xml::Linq::XNode>);
            virtual(9) fn AppendText(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn ConvertTextToNode();
            static fn GetStringValue(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_XContainer1(other: __il::Gc<crate::System::Xml::Linq::XContainer>);
            inst fn Nodes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Xml::Linq::XNode>>>;
            inst fn ReadContentFrom_LoadOptions1(r: __il::Gc<crate::System::Xml::XmlReader>, o: crate::System::Xml::Linq::LoadOptions) = "ReadContentFrom";
            inst fn ReadContentFrom_XmlReader0(r: __il::Gc<crate::System::Xml::XmlReader>) = "ReadContentFrom";
            inst fn RemoveNode(n: __il::Gc<crate::System::Xml::Linq::XNode>);
            inst fn RemoveNodes();
            inst fn RemoveNodesSkipNotify();
            virtual(13) fn ValidateNode(node: __il::Gc<crate::System::Xml::Linq::XNode>, previous: __il::Gc<crate::System::Xml::Linq::XNode>);
            virtual(14) fn ValidateString(s: __il::Gc<__il::Il2CppString>);
            inst fn WriteContentTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XContainer1(other: __il::Gc<crate::System::Xml::Linq::XContainer>) = ".ctor";
            inst fn get_LastNode() -> __il::Gc<crate::System::Xml::Linq::XNode>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Linq+XContainer+ContentReader")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XContainer/ContentReader", feature = "System+Xml+Linq+XContainer+ContentReader")]
    class XContainer_ContentReader: __il::Il2CppObject {
        fields {
            pub _eCache: crate::System::Xml::Linq::NamespaceCache,
            pub _aCache: crate::System::Xml::Linq::NamespaceCache,
            pub _lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>,
            pub _currentContainer: __il::Gc<crate::System::Xml::Linq::XContainer>,
            pub _baseUri: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_XContainer0(rootContainer: __il::Gc<crate::System::Xml::Linq::XContainer>);
            ctor fn New_XmlReader_LoadOptions1(rootContainer: __il::Gc<crate::System::Xml::Linq::XContainer>, r: __il::Gc<crate::System::Xml::XmlReader>, o: crate::System::Xml::Linq::LoadOptions);
            inst fn ReadContentFrom_LoadOptions1(rootContainer: __il::Gc<crate::System::Xml::Linq::XContainer>, r: __il::Gc<crate::System::Xml::XmlReader>, o: crate::System::Xml::Linq::LoadOptions) -> bool = "ReadContentFrom";
            inst fn ReadContentFrom_XContainer_XmlReader0(rootContainer: __il::Gc<crate::System::Xml::Linq::XContainer>, r: __il::Gc<crate::System::Xml::XmlReader>) -> bool = "ReadContentFrom";
            inst fn _ctor_XContainer0(rootContainer: __il::Gc<crate::System::Xml::Linq::XContainer>) = ".ctor";
            inst fn _ctor_XmlReader_LoadOptions1(rootContainer: __il::Gc<crate::System::Xml::Linq::XContainer>, r: __il::Gc<crate::System::Xml::XmlReader>, o: crate::System::Xml::Linq::LoadOptions) = ".ctor";
        }
    }
}
