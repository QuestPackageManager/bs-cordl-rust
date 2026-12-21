use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XStreamingElement")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XStreamingElement", feature = "System+Xml+Linq+XStreamingElement")]
    class XStreamingElement: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<crate::System::Xml::Linq::XName>,
            pub content: __il::Gc<__il::Il2CppObject>,
        }
    }
}
