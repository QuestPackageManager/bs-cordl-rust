use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlUTF8TextWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlUTF8TextWriter", feature = "System+Xml+XmlUTF8TextWriter")]
    class XmlUTF8TextWriter: crate::System::Xml::XmlBaseWriter {
        fields {
            pub writer: __il::Gc<crate::System::Xml::XmlUTF8NodeWriter>,
        }
        methods {
            ctor fn New();
            inst fn SetOutput(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, ownsStream: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
