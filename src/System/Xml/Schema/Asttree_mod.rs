use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Asttree")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Asttree", feature = "System+Xml+Schema+Asttree")]
    class Asttree: __il::Il2CppObject {
        fields {
            pub _fAxisArray: __il::Gc<crate::System::Collections::ArrayList>,
            pub _xpathexpr: __il::Gc<__il::Il2CppString>,
            pub _isField: bool,
            pub _nsmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
        }
        methods {
            inst fn CompileXPath(xPath: __il::Gc<__il::Il2CppString>, isField: bool, nsmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>);
            static fn IsAttribute(ast: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>) -> bool;
            static fn IsDescendantOrSelf(ast: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>) -> bool;
            static fn IsNameTest(ast: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>) -> bool;
            static fn IsSelf(ast: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>) -> bool;
            ctor fn New(xPath: __il::Gc<__il::Il2CppString>, isField: bool, nsmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>);
            inst fn SetURN(axis: __il::Gc<crate::MS::Internal::Xml::XPath::Axis>, nsmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>);
            inst fn _ctor(xPath: __il::Gc<__il::Il2CppString>, isField: bool, nsmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>) = ".ctor";
            inst fn get_SubtreeArray() -> __il::Gc<crate::System::Collections::ArrayList>;
        }
    }
}
