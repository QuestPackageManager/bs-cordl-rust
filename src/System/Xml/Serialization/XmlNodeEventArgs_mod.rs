use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlNodeEventArgs")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlNodeEventArgs", feature = "System+Xml+Serialization+XmlNodeEventArgs")]
    class XmlNodeEventArgs: crate::System::EventArgs {
        fields {
            pub o: __il::Gc<__il::Il2CppObject>,
            pub xmlNode: __il::Gc<crate::System::Xml::XmlNode>,
            pub lineNumber: i32,
            pub linePosition: i32,
        }
        methods {
            ctor fn New(xmlNode: __il::Gc<crate::System::Xml::XmlNode>, lineNumber: i32, linePosition: i32, o: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(xmlNode: __il::Gc<crate::System::Xml::XmlNode>, lineNumber: i32, linePosition: i32, o: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
