use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlTextWriterBase64Encoder")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTextWriterBase64Encoder", feature = "System+Xml+XmlTextWriterBase64Encoder")]
    class XmlTextWriterBase64Encoder: crate::System::Xml::Base64Encoder {
        fields {
            pub xmlTextEncoder: __il::Gc<crate::System::Xml::XmlTextEncoder>,
        }
        methods {
            ctor fn New(xmlTextEncoder: __il::Gc<crate::System::Xml::XmlTextEncoder>);
            virtual(4) fn WriteChars(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            inst fn _ctor(xmlTextEncoder: __il::Gc<crate::System::Xml::XmlTextEncoder>) = ".ctor";
        }
    }
}
