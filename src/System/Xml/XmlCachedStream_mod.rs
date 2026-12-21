use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlCachedStream")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlCachedStream", feature = "System+Xml+XmlCachedStream")]
    class XmlCachedStream: crate::System::IO::MemoryStream {
        fields {
            pub uri: __il::Gc<crate::System::Uri>,
        }
        methods {
            ctor fn New(uri: __il::Gc<crate::System::Uri>, stream: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor(uri: __il::Gc<crate::System::Uri>, stream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
