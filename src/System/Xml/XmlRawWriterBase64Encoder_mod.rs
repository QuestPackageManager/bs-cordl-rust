use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlRawWriterBase64Encoder")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlRawWriterBase64Encoder", feature = "System+Xml+XmlRawWriterBase64Encoder")]
    class XmlRawWriterBase64Encoder: crate::System::Xml::Base64Encoder {
        fields {
            pub rawWriter: __il::Gc<crate::System::Xml::XmlRawWriter>,
        }
        methods {
            ctor fn New(rawWriter: __il::Gc<crate::System::Xml::XmlRawWriter>);
            virtual(4) fn WriteChars(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            inst fn _ctor(rawWriter: __il::Gc<crate::System::Xml::XmlRawWriter>) = ".ctor";
        }
    }
}
