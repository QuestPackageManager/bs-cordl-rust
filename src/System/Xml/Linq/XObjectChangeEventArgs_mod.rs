use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XObjectChangeEventArgs")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XObjectChangeEventArgs", feature = "System+Xml+Linq+XObjectChangeEventArgs")]
    class XObjectChangeEventArgs: crate::System::EventArgs {
        fields {
            pub _objectChange: crate::System::Xml::Linq::XObjectChange,
        }
        methods {
            ctor fn New(objectChange: crate::System::Xml::Linq::XObjectChange);
            inst fn _ctor(objectChange: crate::System::Xml::Linq::XObjectChange) = ".ctor";
        }
    }
}
