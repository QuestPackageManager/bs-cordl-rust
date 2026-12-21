use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+LineInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "LineInfo", feature = "System+Xml+LineInfo")]
    struct LineInfo {
        fields {
            pub lineNo: i32,
            pub linePos: i32,
        }
        methods {
            inst fn Set(lineNo: i32, linePos: i32);
            inst fn _ctor(lineNo: i32, linePos: i32) = ".ctor";
        }
    }
}
