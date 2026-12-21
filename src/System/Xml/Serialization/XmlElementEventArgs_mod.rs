use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlElementEventArgs")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlElementEventArgs", feature = "System+Xml+Serialization+XmlElementEventArgs")]
    class XmlElementEventArgs: crate::System::EventArgs {
        fields {
            pub o: __il::Gc<__il::Il2CppObject>,
            pub elem: __il::Gc<crate::System::Xml::XmlElement>,
            pub qnames: __il::Gc<__il::Il2CppString>,
            pub lineNumber: i32,
            pub linePosition: i32,
        }
        methods {
            ctor fn New(elem: __il::Gc<crate::System::Xml::XmlElement>, lineNumber: i32, linePosition: i32, o: __il::Gc<__il::Il2CppObject>, qnames: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(elem: __il::Gc<crate::System::Xml::XmlElement>, lineNumber: i32, linePosition: i32, o: __il::Gc<__il::Il2CppObject>, qnames: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
