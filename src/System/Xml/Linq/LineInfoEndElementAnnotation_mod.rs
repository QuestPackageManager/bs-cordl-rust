use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+LineInfoEndElementAnnotation")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "LineInfoEndElementAnnotation", feature = "System+Xml+Linq+LineInfoEndElementAnnotation")]
    class LineInfoEndElementAnnotation: crate::System::Xml::Linq::LineInfoAnnotation {
        methods {
            ctor fn New(lineNumber: i32, linePosition: i32);
            inst fn _ctor(lineNumber: i32, linePosition: i32) = ".ctor";
        }
    }
}
