use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+LineInfoAnnotation")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "LineInfoAnnotation", feature = "System+Xml+Linq+LineInfoAnnotation")]
    class LineInfoAnnotation: __il::Il2CppObject {
        fields {
            pub lineNumber: i32,
            pub linePosition: i32,
        }
        methods {
            ctor fn New(lineNumber: i32, linePosition: i32);
            inst fn _ctor(lineNumber: i32, linePosition: i32) = ".ctor";
        }
    }
}
