use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XObjectChangeAnnotation")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XObjectChangeAnnotation", feature = "System+Xml+Linq+XObjectChangeAnnotation")]
    class XObjectChangeAnnotation: __il::Il2CppObject {
        fields {
            pub changing: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::System::Xml::Linq::XObjectChangeEventArgs>>>,
            pub changed: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::System::Xml::Linq::XObjectChangeEventArgs>>>,
        }
    }
}
