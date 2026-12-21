use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlAttributeEventArgs")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlAttributeEventArgs", feature = "System+Xml+Serialization+XmlAttributeEventArgs")]
    class XmlAttributeEventArgs: crate::System::EventArgs {
        fields {
            pub o: __il::Gc<__il::Il2CppObject>,
            pub attr: __il::Gc<crate::System::Xml::XmlAttribute>,
            pub qnames: __il::Gc<__il::Il2CppString>,
            pub lineNumber: i32,
            pub linePosition: i32,
        }
        methods {
            ctor fn New(attr: __il::Gc<crate::System::Xml::XmlAttribute>, lineNumber: i32, linePosition: i32, o: __il::Gc<__il::Il2CppObject>, qnames: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(attr: __il::Gc<crate::System::Xml::XmlAttribute>, lineNumber: i32, linePosition: i32, o: __il::Gc<__il::Il2CppObject>, qnames: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
